//! A read-only, offline help surface. Its navigation and reader state are separate from the editor.

mod article;

use egui::accesskit::{Live, Role};
use egui::{Button, Context, Event, Id, ImeEvent, Key, Modifiers, RichText, Ui, UiBuilder, vec2};

use crate::automation::Registry;
use crate::manual_content::{Block, Manual, Page, SearchHit};
use crate::theme::Tokens;
use article::{Article, Position, heading_text};

const INTRO: &str = "getting-started.md";
const GOALS: &str = "operation-reference.md";
const REFERENCE: &str = "reference/README.md";
const SEARCH_BATCH: usize = 20;

struct Location {
    path: &'static str,
    position: Position,
}

#[derive(Clone, Copy)]
enum Focus {
    Search,
    Article,
}

#[derive(Default)]
struct Search {
    query: String,
    hits: Vec<SearchHit<'static>>,
    extra_results: usize,
    composing: bool,
    offset: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Destination<'a> {
    path: &'a str,
    anchor: Option<&'a str>,
}

#[derive(Clone, Copy)]
enum Surface {
    Modal { can_dock: bool },
    Docked,
}

pub(crate) struct ManualReader {
    open: bool,
    dock_request: bool,
    focus: Option<Focus>,
    install_font: bool,
    japanese_font: bool,
    location: Location,
    jump: Option<String>,
    history: Vec<(Location, Search)>,
    intro_position: Position,
    search: Search,
    article: Article,
    external_link: Option<String>,
}

impl Default for ManualReader {
    fn default() -> Self {
        Self {
            open: false,
            dock_request: false,
            focus: None,
            install_font: true,
            japanese_font: true,
            location: Location { path: INTRO, position: Position::default() },
            jump: None,
            history: Vec::new(),
            intro_position: Position::default(),
            search: Search::default(),
            article: Article::default(),
            external_link: None,
        }
    }
}

impl ManualReader {
    pub(crate) fn modal_id() -> Id {
        Id::unique("manual")
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn open(&mut self) {
        if !self.open {
            self.open = true;
            self.install_font = true;
            self.focus = Some(Focus::Search);
        }
    }

    pub(crate) fn open_getting_started(&mut self) {
        if self.open {
            return;
        }
        if self.location.path != INTRO || !self.search.query.trim().is_empty() {
            self.go(Manual::bundled(), Destination { path: INTRO, anchor: None });
            self.location.position = self.intro_position;
        }
        self.open();
    }

    pub(crate) fn invalidate_fonts(&mut self) {
        self.install_font = true;
        self.article.invalidate_layout();
    }

    pub(crate) fn take_dock_request(&mut self) -> bool {
        std::mem::take(&mut self.dock_request)
    }

    pub(crate) fn search_focused(&self, ctx: &Context) -> bool {
        ctx.memory(|memory| memory.has_focus(search_id()))
    }

    pub(crate) fn accepts_shortcut(&self, ctx: &Context) -> bool {
        !self.search_focused(ctx) || !(self.search.composing || ctx.input(|input| input.events.iter().any(is_ime_composition)))
    }

    pub(crate) fn take_external_link(&mut self) -> Option<String> {
        self.external_link.take()
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.search.composing = false;
    }

    fn go(&mut self, manual: &'static Manual, destination: Destination<'_>) {
        let Some(page) = manual.page(destination.path) else { return };
        if page.path != self.location.path || destination.anchor.is_some() || self.location.position != Position::default() || !self.search.query.is_empty() {
            let previous = std::mem::replace(&mut self.location, Location { path: page.path, position: Position::default() });
            if self.history.len() >= 64 {
                self.history.remove(0);
            }
            self.history.push((previous, std::mem::take(&mut self.search)));
        }
        self.jump = destination.anchor.map(str::to_owned);
        self.focus = Some(Focus::Article);
    }

    fn back(&mut self) {
        if let Some((location, search)) = self.history.pop() {
            self.location = location;
            self.search = search;
            self.jump = None;
            self.focus = Some(if self.search.query.trim().is_empty() { Focus::Article } else { Focus::Search });
        }
    }

    pub(crate) fn show(&mut self, ctx: &Context, auto: &mut Registry, tokens: Tokens, can_dock: bool) {
        if !self.open || !self.prepare_font(ctx) {
            return;
        }
        let size = ctx.content_rect().size();
        let width = (size.x - 52.0).clamp(160.0, 884.0);
        let height = (size.y - 56.0).clamp(160.0, 816.0);
        let modal = egui::Modal::new(Self::modal_id()).frame(egui::Frame::popup(&ctx.style_of(ctx.theme())).fill(tokens.panel_bg)).show(ctx, |ui| {
            ui.scope_builder(UiBuilder::new().accessibility_role(Role::Dialog).accessibility_label(tl!("User Manual")), |ui| {
                ui.set_width(width);
                ui.set_min_height(height);
                self.surface(ui, auto, tokens, height, Surface::Modal { can_dock })
            })
            .inner
        });

        if self.dock_request || modal.inner || modal.should_close() {
            self.close();
            self.focus = None;
            ctx.request_repaint();
        }
    }

    pub(crate) fn show_docked(&mut self, ui: &mut Ui, auto: &mut Registry, tokens: Tokens) -> bool {
        if !self.prepare_font(ui.ctx()) {
            return false;
        }
        let height = ui.available_height();
        let close = ui
            .scope_builder(UiBuilder::new().accessibility_role(Role::Pane).accessibility_label(tl!("User Manual")), |ui| {
                self.surface(ui, auto, tokens, height, Surface::Docked)
            })
            .inner;
        if close {
            self.close();
            self.focus = None;
        }
        close
    }

    fn prepare_font(&mut self, ctx: &Context) -> bool {
        if !std::mem::take(&mut self.install_font) {
            return true;
        }
        // The bundled article text is Japanese even when the app chrome is in another language.
        let japanese_interface = crate::i18n::current() == crate::i18n::Language::Ja;
        self.japanese_font = japanese_interface || crate::i18n::install_japanese_font(ctx);
        if self.japanese_font && !japanese_interface {
            self.article.invalidate_layout();
            ctx.request_repaint();
            return false;
        }
        true
    }

    fn surface(&mut self, ui: &mut Ui, auto: &mut Registry, tokens: Tokens, height: f32, surface: Surface) -> bool {
        let manual = Manual::bundled();
        let top = ui.cursor().top();
        let close = ui
            .horizontal(|ui| {
                ui.label(RichText::new(tl!("User Manual")).font(Tokens::ui(19.0)).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let close = button(ui, auto, "manual.close", tl!("Close"), true, false);
                    let close = if matches!(surface, Surface::Modal { .. }) { close.on_hover_text("Esc") } else { close };
                    if matches!(surface, Surface::Modal { can_dock: true }) && button(ui, auto, "manual.pin", tl!("Keep Manual Open"), true, false).clicked() {
                        self.dock_request = true;
                    }
                    close.clicked()
                })
                .inner
            })
            .inner;

        ui.add_space(5.0);
        if !self.japanese_font {
            let label = if cfg!(target_arch = "wasm32") {
                tl!("Japanese text is unavailable in this Cutset build.")
            } else {
                tl!("Install a Japanese font such as Noto Sans CJK JP, then restart Cutset to read the manual.")
            };
            let notice = ui.label(RichText::new(label).font(Tokens::ui(14.0)));
            notice.ctx.accesskit_node_builder(notice.id, |node| node.set_live(Live::Polite));
            if button(ui, auto, "manual.online", tl!("Open this document online"), true, false).clicked() {
                self.external_link = Some(crate::manual_content::online_page(self.location.path));
            }
        }
        let mut focus = self.focus.take();
        if matches!(surface, Surface::Modal { .. }) && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::F)) {
            focus = Some(Focus::Search);
        }
        let search_id = search_id();
        let search_filter = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: true, tab: false };
        let submit = self.search.take_submit(ui, search_id);
        let search_label = tl!("Search the manual");
        let field = ui.add(
            egui::TextEdit::singleline(&mut self.search.query)
                .id(search_id)
                .return_key(None)
                .event_filter(search_filter)
                .hint_text(search_label)
                .font(Tokens::ui(15.0))
                .desired_width(f32::INFINITY),
        );
        auto.add_response("manual.search", &field, search_label);
        if matches!(focus, Some(Focus::Search)) {
            ui.memory_mut(|memory| memory.request_focus_with_filter(search_id, search_filter));
        }
        if field.changed() {
            self.search.hits = manual.search(&self.search.query);
            self.search.offset = 0.0;
            self.search.extra_results = 0;
        }
        ui.add_space(4.0);

        let mut destination = None;
        let mut back = false;
        let searching = !self.search.query.trim().is_empty();
        ui.horizontal_wrapped(|ui| {
            back = button(ui, auto, "manual.back", tl!("Back"), !self.history.is_empty(), false).clicked();
            for (path, id, label) in [
                (INTRO, "manual.gettingStarted", tl!("Getting Started")),
                (GOALS, "manual.goals", tl!("Find by Goal")),
                (REFERENCE, "manual.reference", tl!("Feature Reference")),
            ] {
                let selected = !searching && self.location.path == path;
                if button(ui, auto, id, label, true, selected).clicked() {
                    destination = Some(Destination { path, anchor: None });
                }
            }
        });

        if searching {
            ui.separator();
            let body_height = (height - (ui.cursor().top() - top)).max(32.0);
            if destination.is_none() && !back {
                destination = search_results(ui, auto, &mut self.search, body_height, submit);
            }
        } else if let Some(page) = manual.page(self.location.path) {
            if destination.is_none() && !back {
                destination = page_outline(ui, auto, page);
            }
            ui.separator();
            let body_height = (height - (ui.cursor().top() - top)).max(32.0);
            let body = self.article.show(
                ui,
                auto,
                tokens,
                manual,
                page,
                article::View {
                    height: body_height,
                    position: self.location.position,
                    jump: self.jump.take().as_deref(),
                    focus: matches!(focus, Some(Focus::Article)),
                },
            );
            self.location.position = body.position;
            if page.path == INTRO {
                self.intro_position = body.position;
            }
            destination = destination.or(body.destination);
            if let Some(url) = body.external_link {
                self.external_link = Some(url);
            }
        }
        if back {
            self.back();
            ui.ctx().request_repaint();
        } else if let Some(destination) = destination {
            self.go(manual, destination);
            ui.ctx().request_repaint();
        }
        close
    }
}

fn search_id() -> Id {
    Id::unique("manual.search")
}

fn is_ime_composition(event: &Event) -> bool {
    matches!(event, Event::Ime(ImeEvent::Preedit { .. } | ImeEvent::Commit(_)))
}

impl Search {
    fn take_submit(&mut self, ui: &Ui, id: Id) -> bool {
        let focused = ui.memory(|memory| memory.has_focus(id));
        if !focused {
            self.composing = false;
            return false;
        }
        ui.input_mut(|input| {
            let mut handled_by_ime = self.composing;
            for event in &input.events {
                match event {
                    Event::Ime(ImeEvent::Preedit { text, .. }) => {
                        self.composing = !text.is_empty();
                        handled_by_ime = true;
                    }
                    Event::Ime(ImeEvent::Commit(_)) => {
                        self.composing = false;
                        handled_by_ime = true;
                    }
                    _ => {}
                }
            }
            // Commit or empty preedit often arrives alongside Return or Escape. Consume that
            // key before TextEdit or the modal can end the search or move its focus.
            let enter = input.consume_key(Modifiers::NONE, Key::Enter);
            if handled_by_ime {
                input.consume_key(Modifiers::NONE, Key::Escape);
            }
            enter && !handled_by_ime
        })
    }
}

fn button(ui: &mut Ui, auto: &mut Registry, id: &str, label: &str, enabled: bool, selected: bool) -> egui::Response {
    let response = ui.add_enabled(enabled, Button::new(RichText::new(label).font(Tokens::ui(14.0))).selected(selected).min_size(vec2(0.0, 27.0)));
    auto.add_response(id, &response, label);
    response
}

fn page_outline(ui: &mut Ui, auto: &mut Registry, page: &'static Page) -> Option<Destination<'static>> {
    if !page.blocks.iter().any(|b| matches!(b, Block::Heading { level: 2.., .. })) {
        return None;
    }
    let mut destination = None;
    let label = tl!("On this page");
    let combo = crate::legacy_dropdown::Dropdown::from_id_salt("manual.outline").selected_text(label).width(186.0).height(280.0).show_ui(ui, |ui| {
        ui.set_max_width(460.0);
        for block in &page.blocks {
            if let Block::Heading { level: 2.., anchor, text } = block {
                let label = heading_text(text);
                let response = ui.add(Button::new(&label).frame(false).wrap());
                auto.add_response(&format!("manual.outline.{anchor}"), &response, &label);
                if response.clicked() {
                    destination = Some(Destination { path: page.path, anchor: Some(anchor) });
                    ui.close();
                }
            }
        }
    });
    auto.add_response("manual.outline", &combo.response, label);
    destination
}

fn search_results(ui: &mut Ui, auto: &mut Registry, search: &mut Search, body_height: f32, submit: bool) -> Option<Destination<'static>> {
    if search.hits.is_empty() {
        ui.add_space(7.0);
        let label = tl!("No matching pages");
        let status = ui.label(RichText::new(label).font(Tokens::ui(16.0)));
        auto.add_response("manual.noResults", &status, label);
        status.ctx.accesskit_node_builder(status.id, |node| node.set_live(Live::Polite));
        if button(ui, auto, "manual.noResults.reference", tl!("Feature Reference"), true, false).clicked() {
            return Some(Destination { path: REFERENCE, anchor: None });
        }
        return None;
    }
    let first = search.hits.first().map(|hit| Destination { path: hit.path, anchor: hit.anchor });
    let results = egui::ScrollArea::vertical()
        .id_salt("manual.search.results")
        .animated(false)
        .auto_shrink(false)
        .max_height(body_height)
        .vertical_scroll_offset(search.offset)
        .show(ui, |ui| {
            let mut destination = None;
            let visible = SEARCH_BATCH + search.extra_results;
            for (index, hit) in search.hits.iter().take(visible).enumerate() {
                let label = if hit.section == hit.title || hit.section.is_empty() { hit.title.to_owned() } else { format!("{} / {}", hit.title, hit.section) };
                let item = ui.add(Button::new(RichText::new(&label).font(Tokens::ui(16.0)).strong()).wrap().min_size(vec2(0.0, 28.0)));
                auto.add_response(&format!("manual.result.{index}"), &item, &label);
                item.ctx.accesskit_node_builder(item.id, |node| node.set_description(hit.excerpt.clone()));
                if item.clicked() {
                    destination = Some(Destination { path: hit.path, anchor: hit.anchor });
                } else if item.gained_focus() {
                    item.scroll_to_me(None);
                }
                ui.add(egui::Label::new(RichText::new(&hit.excerpt).font(Tokens::ui(14.0))).wrap());
                ui.separator();
            }
            if search.hits.len() > visible && button(ui, auto, "manual.showMore", tl!("Show more results"), true, false).clicked() {
                search.extra_results += SEARCH_BATCH;
                ui.ctx().request_repaint();
            }
            destination
        });
    search.offset = results.state.clamped_offset().y;
    results.inner.or(if submit { first } else { None })
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use super::{ManualReader, Position, Registry, Tokens};
    use crate::theme::{self, ThemeKind};

    fn reader_harness() -> Harness<'static, ManualReader> {
        let tokens = Tokens::for_kind(ThemeKind::Dark);
        let mut reader = ManualReader::default();
        reader.open();
        let mut registry = Registry::default();
        let mut harness = Harness::builder().with_size([900.0, 600.0]).with_context_setup(move |ctx| theme::install(ctx, &tokens)).build_ui_state(
            move |ui, reader: &mut ManualReader| {
                registry.begin_frame();
                reader.show(ui.ctx(), &mut registry, tokens, true);
            },
            reader,
        );
        harness.run_steps(3);
        harness
    }

    #[test]
    fn outline_jump_survives_escape_and_reopening() {
        let mut harness = reader_harness();
        harness.check_accessibility();
        harness.get_by_label("On this page").click();
        harness.run_steps(2);
        harness.get_by_role_and_label(egui::Role::Button, "3. 終わりを少し短くする").click();
        harness.run_steps(3);
        let anchor_offset = harness.state().location.position;
        assert!(anchor_offset > Position::default());

        for _ in 0..2 {
            let before = harness.state().location.position;
            harness.key_press(egui::Key::ArrowDown);
            harness.run_steps(2);
            assert!(harness.state().location.position > before);
        }

        harness.key_press(egui::Key::PageDown);
        harness.run_steps(2);
        let keyboard_offset = harness.state().location.position;
        assert!(keyboard_offset > anchor_offset);

        harness.event(egui::Event::PointerMoved(egui::pos2(450.0, 440.0)));
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            source: egui::MouseWheelSource::Wheel,
            delta: egui::vec2(0.0, 120.0),
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
        });
        harness.run_steps(6);
        let reading_offset = harness.state().location.position;
        assert!(reading_offset < keyboard_offset);

        harness.key_press(egui::Key::Escape);
        harness.run_steps(2);
        assert!(!harness.state().is_open());
        harness.state_mut().open_getting_started();
        harness.run_steps(3);
        assert_eq!(harness.state().location.position, reading_offset);
    }

    #[test]
    fn ime_confirm_and_cancel_keep_the_manual_search_open() {
        let mut harness = reader_harness();
        harness.event(egui::Event::Ime(egui::ImeEvent::Preedit { text: "じまく".into(), active_range_chars: None }));
        harness.run_steps(3);
        harness.key_press(egui::Key::Enter);
        harness.event(egui::Event::Ime(egui::ImeEvent::Commit("字幕".into())));
        harness.run_steps(2);
        assert_eq!(harness.state().search.query, "字幕");
        assert!(!harness.state().search.hits.is_empty());

        harness.event(egui::Event::Ime(egui::ImeEvent::Preedit { text: " あ".into(), active_range_chars: None }));
        harness.run_steps(3);
        harness.key_press(egui::Key::Escape);
        harness.event(egui::Event::Ime(egui::ImeEvent::Preedit { text: String::new(), active_range_chars: None }));
        harness.run_steps(2);
        assert!(harness.state().is_open());

        harness.key_press(egui::Key::Escape);
        harness.run_steps(2);
        assert!(!harness.state().is_open());
    }

    #[test]
    fn tab_reveals_search_results_below_the_fold() {
        let mut harness = reader_harness();
        harness.set_size(egui::vec2(700.0, 460.0));
        harness.event(egui::Event::Text("字幕".into()));
        harness.run_steps(3);
        assert!(harness.state().search.hits.len() > 10);
        assert_eq!(harness.state().search.offset, 0.0);
        for _ in 0..12 {
            harness.key_press(egui::Key::Tab);
            harness.run_steps(2);
        }
        assert!(harness.state().search.offset > 0.0);
    }

    #[test]
    fn pinning_reflows_the_same_passage_and_leaves_editor_typing_alone() {
        struct Fixture {
            reader: ManualReader,
            docked: bool,
            editor: String,
        }

        let tokens = Tokens::for_kind(ThemeKind::Dark);
        let mut reader = ManualReader::default();
        reader.open();
        let mut registry = Registry::default();
        let mut harness = Harness::builder().with_size([900.0, 600.0]).with_context_setup(move |ctx| theme::install(ctx, &tokens)).build_ui_state(
            move |ui, fixture: &mut Fixture| {
                registry.begin_frame();
                if fixture.docked {
                    ui.horizontal_top(|ui| {
                        let edit = ui.add(egui::TextEdit::singleline(&mut fixture.editor).hint_text("Editor field").desired_width(100.0));
                        crate::widgets::accessible_name(edit, "Editor field");
                        ui.vertical(|ui| {
                            ui.set_width(320.0);
                            if fixture.reader.show_docked(ui, &mut registry, tokens) {
                                fixture.docked = false;
                            }
                        });
                    });
                } else {
                    fixture.reader.show(ui.ctx(), &mut registry, tokens, true);
                    fixture.docked = fixture.reader.take_dock_request();
                    if fixture.docked {
                        ui.ctx().request_repaint();
                    }
                }
            },
            Fixture { reader, docked: false, editor: String::new() },
        );
        harness.run_steps(3);
        harness.get_by_label("On this page").click();
        harness.run_steps(2);
        harness.get_by_role_and_label(egui::Role::Button, "1. 練習に使う映像を選ぶ").click();
        harness.run_steps(3);
        let position = harness.state().reader.location.position;
        assert!(position > Position::default());
        harness.get_by_label("Keep Manual Open").click();
        harness.run_steps(3);
        let fixture = harness.state();
        assert!(fixture.docked);
        assert!(!fixture.reader.is_open());
        assert_eq!(fixture.reader.location.position.row, position.row);
        assert!(harness.query_all_by_role_and_label(egui::Role::ColumnHeader, "使う映像").next().is_some());
        harness.check_accessibility();

        harness.get_by_role_and_label(egui::Role::TextInput, "Editor field").click();
        harness.run_steps(2);
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
        harness.event(egui::Event::Text("Trim".into()));
        harness.run_steps(2);
        assert_eq!(harness.state().editor, "Trim");
        assert!(harness.state().reader.search.query.is_empty());
    }
}
