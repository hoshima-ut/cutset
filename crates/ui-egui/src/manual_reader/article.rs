use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;

use egui::accesskit::{Live, Role};
use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Color32, Galley, Id, Key, Modifiers, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2};

use crate::automation::Registry;
use crate::manual_content::{Block, Link, Manual, Page, Span};
use crate::theme::Tokens;

use super::Destination;

const STACK_TABLE_BELOW: f32 = 440.0;
const TABLE_CELL_PADDING: f32 = 7.0;

#[derive(Default)]
pub(super) struct Article {
    layout: Option<Layout>,
    textures: HashMap<&'static str, Option<egui::TextureHandle>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub(super) struct Position {
    // The same document row can have a different visual height in the docked panel.
    pub(super) row: usize,
    fraction: f32,
}

pub(super) struct View<'a> {
    pub height: f32,
    pub position: Position,
    pub jump: Option<&'a str>,
    pub focus: bool,
}

pub(super) struct Shown {
    pub position: Position,
    pub destination: Option<Destination<'static>>,
    pub external_link: Option<String>,
}

impl Article {
    pub(super) fn invalidate_layout(&mut self) {
        self.layout = None;
    }

    pub(super) fn show(&mut self, ui: &mut Ui, auto: &mut Registry, tokens: Tokens, manual: &'static Manual, page: &'static Page, view: View<'_>) -> Shown {
        let width = (ui.available_width() - 22.0).floor().max(40.0);
        let scale = ui.ctx().pixels_per_point();
        let layout = self.layout.get_or_insert_with(|| Layout::new(ui, manual, page, width));
        if layout.page != page.path || layout.width != width || layout.scale != scale {
            *layout = Layout::new(ui, manual, page, width);
        }

        let scope = UiBuilder::new()
            .id_salt("manual.article")
            .accessibility_role(Role::Document)
            .accessibility_label(&page.title)
            .language("ja")
            .sense(Sense::focusable_noninteractive());
        let response = ui.scope_builder(scope, |ui| {
            let id = ui.unique_id();
            let keyboard_filter = egui::EventFilter { vertical_arrows: true, ..Default::default() };
            if view.focus {
                ui.memory_mut(|m| m.request_focus_with_filter(id, keyboard_filter));
            }
            let has_focus = ui.ctx().memory(|m| m.has_focus(id));
            let mut offset = view.jump.and_then(|anchor| layout.anchors.get(anchor).copied()).unwrap_or_else(|| layout.offset_at(view.position));
            if has_focus {
                ui.memory_mut(|m| m.set_focus_lock_filter(id, keyboard_filter));
                offset = keyboard_offset(ui, view.height, offset, layout.height);
            }
            let output = egui::ScrollArea::vertical()
                .id_salt("manual.article.scroll")
                .animated(false)
                .auto_shrink(false)
                .max_height(view.height)
                .content_margin(0.0)
                .vertical_scroll_offset(offset)
                .show_viewport(ui, |ui, viewport| {
                    let origin = ui.max_rect().min + vec2(6.0, 0.0);
                    ui.set_min_size(vec2(layout.width + 6.0, layout.height));
                    // Render about one screen ahead so Tab can reach the next link across the viewport edge.
                    let start = layout.rows.partition_point(|row| row.top + row.height < viewport.top() - viewport.height());
                    let mut draw = Drawing { ui, auto, tokens, manual, page, textures: &mut self.textures, destination: None, external_link: None };
                    for (index, row) in layout.rows.iter().enumerate().skip(start).take_while(|(_, row)| row.top < viewport.bottom() + viewport.height()) {
                        row.draw(&mut draw, index, origin + vec2(0.0, row.top), layout.width);
                    }
                    (draw.destination, draw.external_link)
                });
            if has_focus {
                ui.painter().rect_stroke(output.inner_rect, 3.0, Stroke::new(1.0, tokens.focus), StrokeKind::Inside);
            }
            ui.ctx().accesskit_node_builder(id, |node| {
                node.set_live(Live::Polite);
            });
            Shown { position: layout.position_at(output.state.clamped_offset().y), destination: output.inner.0, external_link: output.inner.1 }
        });
        auto.add_response("manual.page", &response.response, &page.title);
        response.inner
    }
}

fn keyboard_offset(ui: &Ui, height: f32, current: f32, total: f32) -> f32 {
    ui.input_mut(|i| {
        let mut pressed = |key| i.consume_key(Modifiers::NONE, key);
        if pressed(Key::Home) {
            0.0
        } else if pressed(Key::End) {
            total
        } else if pressed(Key::PageDown) {
            current + height * 0.9
        } else if pressed(Key::PageUp) {
            current - height * 0.9
        } else if pressed(Key::ArrowDown) {
            current + 42.0
        } else if pressed(Key::ArrowUp) {
            current - 42.0
        } else {
            current
        }
    })
    .clamp(0.0, (total - height).max(0.0))
}

struct Layout {
    page: &'static str,
    width: f32,
    scale: f32,
    height: f32,
    rows: Vec<Row>,
    anchors: HashMap<&'static str, f32>,
}

impl Layout {
    fn offset_at(&self, position: Position) -> f32 {
        self.rows.get(position.row).map_or(0.0, |row| row.top + row.height * position.fraction)
    }

    fn position_at(&self, offset: f32) -> Position {
        if offset <= 0.0 {
            return Position::default();
        }
        let row = self.rows.partition_point(|row| row.top <= offset).saturating_sub(1);
        self.rows.get(row).map_or_else(Position::default, |item| Position { row, fraction: ((offset - item.top) / item.height.max(1.0)).clamp(0.0, 1.0) })
    }

    fn new(ui: &Ui, manual: &'static Manual, page: &'static Page, width: f32) -> Self {
        let mut top = 8.0;
        let mut rows = vec![Row { top: 0.0, height: top, content: Content::Space }];
        let mut anchors = HashMap::new();
        let mut add = |content: Content| {
            let height = content.height(ui, width, Paint::measure(manual, page.path));
            rows.push(Row { top, height, content });
            top += height;
        };
        for block in &page.blocks {
            match block {
                Block::Heading { level, anchor, text } => {
                    // The anchor follows the same row geometry as rendering, including long tables.
                    add(Content::Text { spans: text, style: TextStyle::Heading(*level, anchor), mark: "" });
                }
                Block::Paragraph(text) => add(Content::Text { spans: text, style: TextStyle::Paragraph, mark: "" }),
                Block::ListItem { mark, text } => add(Content::Text { spans: text, style: TextStyle::ListItem, mark }),
                Block::Table { header, rows } => {
                    add(Content::Table { cells: header, labels: header, header: true, stripe: false, anchor: None });
                    for (index, row) in rows.iter().enumerate() {
                        add(Content::Table { cells: &row.cells, labels: header, header: false, stripe: index % 2 == 0, anchor: Some(&row.search_anchor) });
                    }
                    add(Content::Space);
                }
                Block::Image { alt, target } => {
                    let asset = manual.image(page.path, target).and_then(|(id, bytes)| Image::new(id, bytes, width));
                    add(Content::Image { alt, asset });
                }
                Block::Code(code) => add(Content::Code(code)),
                Block::Rule => add(Content::Space),
            }
        }
        for row in &rows {
            match row.content {
                Content::Text { style: TextStyle::Heading(_, anchor), .. } | Content::Table { anchor: Some(anchor), .. } => {
                    anchors.insert(anchor, (row.top - 6.0).max(0.0));
                }
                _ => {}
            }
        }
        Self { page: page.path, width, scale: ui.ctx().pixels_per_point(), height: top + 12.0, rows, anchors }
    }
}

struct Row {
    top: f32,
    height: f32,
    content: Content,
}

enum Content {
    Text { spans: &'static [Span], style: TextStyle, mark: &'static str },
    Table { cells: &'static [Vec<Span>], labels: &'static [Vec<Span>], header: bool, stripe: bool, anchor: Option<&'static str> },
    Image { alt: &'static str, asset: Option<Image> },
    Code(&'static str),
    Space,
}

impl Content {
    fn height(&self, ui: &Ui, width: f32, no_colors: Paint) -> f32 {
        match self {
            Self::Text { spans, style, mark } => layout_text(ui, spans, *style, mark, width, no_colors).0.rect.height() + style.top() + style.bottom(),
            Self::Table { cells, labels, header, .. } if width < STACK_TABLE_BELOW => {
                if *header {
                    return 0.0;
                }
                let text_width = width - 2.0 * TABLE_CELL_PADDING;
                TABLE_CELL_PADDING
                    + stacked_cells(cells, labels)
                        .map(|(style, spans)| layout_text(ui, spans, style, "", text_width, no_colors).0.rect.height() + style.table_spacing())
                        .sum::<f32>()
            }
            Self::Table { cells, header, .. } => {
                let style = TextStyle::Cell(*header);
                cells
                    .iter()
                    .enumerate()
                    .map(|(index, spans)| layout_text(ui, spans, style, "", column_width(width, cells.len(), index) - 14.0, no_colors).0.rect.height())
                    .fold(0.0, f32::max)
                    + 12.0
            }
            Self::Image { alt, asset } => {
                let caption = ui.painter().layout((*alt).to_owned(), Tokens::ui(13.0), Color32::WHITE, width);
                asset.as_ref().map_or(24.0, |image| image.size.y) + caption.rect.height() + 18.0
            }
            Self::Code(code) => code_layout(ui, code, width - 20.0, Color32::WHITE).rect.height() + 24.0,
            Self::Space => 14.0,
        }
    }
}

fn stacked_cells(cells: &'static [Vec<Span>], labels: &'static [Vec<Span>]) -> impl Iterator<Item = (TextStyle, &'static [Span])> {
    cells.iter().enumerate().flat_map(|(index, cell)| {
        labels.get(index).into_iter().map(|label| (TextStyle::Cell(true), label.as_slice())).chain(std::iter::once((TextStyle::Cell(false), cell.as_slice())))
    })
}

fn column_width(width: f32, count: usize, index: usize) -> f32 {
    match (count, index) {
        (2, 0) => width * 0.32,
        (2, _) => width * 0.68,
        (3, 0) => width * 0.34,
        (3, 1) => width * 0.24,
        (3, _) => width * 0.42,
        _ => width / count.max(1) as f32,
    }
}

#[derive(Clone, Copy)]
enum TextStyle {
    Heading(u8, &'static str),
    Paragraph,
    ListItem,
    Cell(bool),
}

impl TextStyle {
    fn size(self) -> f32 {
        match self {
            Self::Heading(1, _) => 28.0,
            Self::Heading(2, _) => 21.0,
            Self::Heading(..) => 17.0,
            Self::Cell(true) => 13.0,
            Self::Cell(false) => 14.0,
            _ => 16.0,
        }
    }

    fn top(self) -> f32 {
        match self {
            Self::Heading(1, _) => 0.0,
            Self::Heading(..) => 9.0,
            _ => 0.0,
        }
    }

    fn bottom(self) -> f32 {
        match self {
            Self::ListItem => 5.0,
            Self::Heading(1, _) => 13.0,
            _ => 9.0,
        }
    }

    fn table_spacing(self) -> f32 {
        if matches!(self, Self::Cell(true)) { 0.0 } else { TABLE_CELL_PADDING }
    }

    fn role(self) -> Role {
        match self {
            Self::Heading(..) => Role::Heading,
            Self::Paragraph => Role::Paragraph,
            Self::ListItem => Role::ListItem,
            Self::Cell(true) => Role::ColumnHeader,
            Self::Cell(false) => Role::Cell,
        }
    }
}

#[derive(Clone, Copy)]
struct Paint {
    text: Color32,
    code: Color32,
    link: Color32,
    manual: &'static Manual,
    page: &'static str,
}

impl Paint {
    fn measure(manual: &'static Manual, page: &'static str) -> Self {
        Self { text: Color32::WHITE, code: Color32::TRANSPARENT, link: Color32::WHITE, manual, page }
    }
}

struct LinkRun {
    label: &'static str,
    target: Link,
    start: usize,
    end: usize,
}

fn layout_text(ui: &Ui, spans: &'static [Span], style: TextStyle, mark: &str, width: f32, paint: Paint) -> (Arc<Galley>, Vec<LinkRun>) {
    let size = style.size();
    let base = TextFormat { font_id: Tokens::ui(size), color: paint.text, line_height: Some(size * 1.55), ..Default::default() };
    let mut job = LayoutJob::default();
    job.wrap.max_width = width.max(1.0);
    let mut runs = Vec::new();
    let mut cursor = 0;
    if !mark.is_empty() {
        let text = format!("{mark} ");
        job.append(&text, 0.0, base.clone());
        cursor = text.chars().count();
    }
    for span in spans {
        let mut format = base.clone();
        let value = match span {
            Span::Text(value) => value,
            Span::Strong(value) => {
                format.font_id = Tokens::semibold(size);
                value
            }
            Span::Emphasis(value) => {
                format.italics = true;
                value
            }
            Span::Code(value) => {
                format.font_id = Tokens::mono(size - 1.0);
                format.background = paint.code;
                value
            }
            Span::Link { label, target } => {
                format.color = paint.link;
                format.underline = Stroke::new(1.0, paint.link);
                let target = paint.manual.link(paint.page, target);
                let suffix = if matches!(target, Link::External(_)) { " ↗" } else { "" };
                let start = cursor;
                cursor += label.chars().count() + suffix.chars().count();
                runs.push(LinkRun { label, target, start, end: cursor });
                job.append(label, 0.0, format.clone());
                job.append(suffix, 0.0, format);
                continue;
            }
        };
        cursor += value.chars().count();
        job.append(value, 0.0, format);
    }
    (ui.painter().layout_job(job), runs)
}

pub(super) fn heading_text(spans: &[Span]) -> String {
    spans
        .iter()
        .map(|span| match span {
            Span::Text(text) | Span::Strong(text) | Span::Emphasis(text) | Span::Code(text) => text.as_str(),
            Span::Link { label, .. } => label,
        })
        .collect()
}

fn code_layout(ui: &Ui, code: &str, width: f32, text: Color32) -> Arc<Galley> {
    ui.painter().layout(code.to_owned(), Tokens::mono(14.0), text, width.max(1.0))
}

struct Image {
    id: &'static str,
    bytes: &'static [u8],
    size: Vec2,
}

impl Image {
    fn new(id: &'static str, bytes: &'static [u8], width: f32) -> Option<Self> {
        let (w, h) = image::ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::Png).into_dimensions().ok()?;
        let original = vec2(w as f32, h as f32);
        let scale = (width / original.x).min(460.0 / original.y).min(1.0);
        Some(Self { id, bytes, size: original * scale })
    }

    fn texture(&self, ui: &Ui) -> Option<egui::TextureHandle> {
        let rgba = image::load_from_memory_with_format(self.bytes, image::ImageFormat::Png).ok()?.into_rgba8();
        let image = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
        Some(ui.ctx().load_texture(self.id, image, egui::TextureOptions::LINEAR))
    }
}

struct Drawing<'a> {
    ui: &'a mut Ui,
    auto: &'a mut Registry,
    tokens: Tokens,
    manual: &'static Manual,
    page: &'static Page,
    textures: &'a mut HashMap<&'static str, Option<egui::TextureHandle>>,
    destination: Option<Destination<'static>>,
    external_link: Option<String>,
}

impl Row {
    fn draw(&self, draw: &mut Drawing<'_>, index: usize, pos: Pos2, width: f32) {
        if self.height <= 0.0 {
            return;
        }
        let id = draw.ui.make_persistent_id((draw.page.path, index));
        match &self.content {
            Content::Text { spans, style, mark } => {
                draw.text(id, spans, *style, mark, pos + vec2(0.0, style.top()), width);
            }
            Content::Table { cells, labels, header, stripe, anchor } => {
                let style = TextStyle::Cell(*header);
                let rect = Rect::from_min_size(pos, vec2(width, self.height));
                if *header || *stripe {
                    draw.ui.painter().rect_filled(rect, 0, if *header { draw.tokens.field_bg } else { draw.tokens.row_alt });
                }
                if let Some(anchor) = anchor.filter(|_| draw.ui.is_rect_visible(rect)) {
                    let label = cells.first().map_or_else(String::new, |spans| heading_text(spans));
                    draw.auto.add(&format!("manual.row.{anchor}"), rect, &label);
                }
                if width < STACK_TABLE_BELOW {
                    let mut y = pos.y + TABLE_CELL_PADDING;
                    for (index, (style, spans)) in stacked_cells(cells, labels).enumerate() {
                        y += draw.text(id.with(index), spans, style, "", pos2(pos.x + TABLE_CELL_PADDING, y), width - 2.0 * TABLE_CELL_PADDING)
                            + style.table_spacing();
                    }
                    return;
                }
                let mut x = pos.x;
                for (column, spans) in cells.iter().enumerate() {
                    let cell_width = column_width(width, cells.len(), column);
                    draw.text(id.with(column), spans, style, "", pos2(x + 7.0, pos.y + 6.0), cell_width - 14.0);
                    x += cell_width;
                    if column + 1 < cells.len() {
                        draw.ui.painter().vline(x, rect.y_range(), Stroke::new(1.0, draw.tokens.separator));
                    }
                }
                if *header {
                    draw.ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, draw.tokens.separator));
                }
            }
            Content::Image { alt, asset } => self.draw_image(draw, id, pos, width, alt, asset.as_ref()),
            Content::Code(code) => {
                let rect = Rect::from_min_size(pos, vec2(width, self.height - 8.0));
                draw.ui.painter().rect_filled(rect, 4.0, draw.tokens.field_bg);
                let galley = code_layout(draw.ui, code, width - 20.0, draw.tokens.text);
                draw.ui.painter().galley(pos + vec2(10.0, 8.0), galley, draw.tokens.text);
                draw.ui.interact(rect, id, Sense::hover()).widget_info(|| WidgetInfo::labeled(Role::Code, true, *code));
            }
            Content::Space => {}
        }
    }

    fn draw_image(&self, draw: &mut Drawing<'_>, id: Id, pos: Pos2, width: f32, alt: &str, asset: Option<&Image>) {
        let rect = Rect::from_min_size(pos, vec2(width, self.height));
        // Visibility here is strict: scanning ahead to find the next link should not decode artwork.
        if !draw.ui.is_rect_visible(rect) {
            return;
        }
        let mut y = pos.y;
        let shown = asset.is_some_and(|image| {
            let texture = draw.textures.entry(image.id).or_insert_with(|| image.texture(draw.ui));
            let Some(texture) = texture else { return false };
            let rect = Rect::from_min_size(pos, image.size);
            draw.ui.painter().image(texture.id(), rect, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
            draw.ui.interact(rect, id, Sense::hover()).widget_info(|| WidgetInfo::labeled(Role::Image, true, alt));
            y += image.size.y;
            true
        });
        if !shown {
            let galley = draw.ui.painter().layout_no_wrap(tl!("Image unavailable").to_owned(), Tokens::ui(14.0), draw.tokens.text_dim);
            draw.ui.painter().galley(pos, galley, draw.tokens.text_dim);
            y += 24.0;
        }
        let caption = draw.ui.painter().layout(alt.to_owned(), Tokens::ui(13.0), draw.tokens.text_dim, width);
        let caption_origin = pos2(pos.x, y + 6.0);
        let response = draw.ui.interact(caption.rect.translate(caption_origin.to_vec2()), id.with("caption"), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::FigureCaption, true, alt));
        draw.ui.painter().galley(caption_origin, caption, draw.tokens.text_dim);
    }
}

impl Drawing<'_> {
    fn text(&mut self, id: Id, spans: &'static [Span], style: TextStyle, mark: &str, pos: Pos2, width: f32) -> f32 {
        let paint = Paint { text: self.tokens.text, code: self.tokens.field_bg, link: self.tokens.hot_text, manual: self.manual, page: self.page.path };
        let (galley, runs) = layout_text(self.ui, spans, style, mark, width, paint);
        let rect = galley.rect.translate(pos.to_vec2());
        let response = self.ui.interact(rect, id, Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(style.role(), true, &galley.job.text));
        if let TextStyle::Heading(level, anchor) = style {
            self.ui.ctx().accesskit_node_builder(id, |node| node.set_level(usize::from(level.saturating_sub(1))));
            if self.ui.is_rect_visible(rect) {
                self.auto.add_response(&format!("manual.heading.{anchor}"), &response, &galley.job.text);
            }
        }
        self.ui.painter().galley(pos, Arc::clone(&galley), paint.text);
        for (index, link) in runs.iter().enumerate() {
            self.link(id.with(index), &galley, pos, link);
        }
        rect.height()
    }

    fn link(&mut self, id: Id, galley: &Galley, pos: Pos2, run: &LinkRun) {
        let target = &run.target;
        let mut offset = 0;
        let rects: Vec<_> = galley
            .rows
            .iter()
            .filter_map(|row| {
                let first = run.start.saturating_sub(offset);
                let end = run.end.saturating_sub(offset).min(row.glyphs.len());
                offset += row.glyphs.len() + usize::from(row.ends_with_newline);
                let glyphs = row.glyphs.get(first..end)?;
                let left = glyphs.iter().map(|g| g.pos.x).reduce(f32::min)?;
                let right = glyphs.iter().map(|g| g.max_x()).reduce(f32::max)?;
                let origin = pos + row.pos.to_vec2();
                Some(Rect::from_min_max(origin + vec2(left, 0.0), origin + vec2(right, row.size.y)))
            })
            .collect();
        let Some(first_rect) = rects.first().copied() else { return };
        let response = self.ui.interact(first_rect, id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        response.widget_info(|| WidgetInfo::labeled(Role::Link, !matches!(target, Link::Unavailable), run.label));
        if self.ui.is_rect_visible(first_rect) {
            self.auto.add_response(&format!("manual.link.{:016x}", id.value()), &response, run.label);
        }
        if matches!(target, Link::External(_)) {
            response.clone().on_hover_text(tl!("Open this document online"));
        }
        let mut activated = response.clicked();
        for (index, rect) in rects.iter().skip(1).enumerate() {
            let part = self.ui.interact(*rect, id.with(index), Sense::CLICK).on_hover_cursor(egui::CursorIcon::PointingHand);
            activated |= part.clicked();
        }
        if response.gained_focus() {
            response.scroll_to_me(Some(Align::Center));
        }
        if response.has_focus() {
            for rect in rects {
                self.ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.0, self.tokens.focus), StrokeKind::Inside);
            }
        }
        if activated {
            match target {
                Link::Internal { path, anchor } => {
                    if let Some(page) = self.manual.page(path) {
                        // Store the owned fragment only when following the link.
                        self.destination = Some(Destination {
                            path: page.path,
                            anchor: page.blocks.iter().find_map(|block| {
                                if let Block::Heading { anchor: candidate, .. } = block {
                                    (Some(candidate.as_str()) == anchor.as_deref()).then_some(candidate.as_str())
                                } else {
                                    None
                                }
                            }),
                        });
                    }
                }
                Link::External(url) => self.external_link = Some(url.clone()),
                Link::Unavailable => {}
            }
        }
    }
}
