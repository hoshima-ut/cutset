//! The desktop manual is the Markdown shipped with this build, parsed once on first use.

use std::collections::HashSet;
use std::iter::Peekable;
use std::sync::OnceLock;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

mod paths;

include!(concat!(env!("OUT_DIR"), "/manual.rs"));

pub(crate) struct Manual {
    pub(crate) pages: Vec<Page>,
}

pub(crate) struct Page {
    pub(crate) path: &'static str,
    pub(crate) title: String,
    pub(crate) blocks: Vec<Block>,
    sections: Vec<SearchSection>,
}

pub(crate) enum Block {
    Heading { level: u8, anchor: String, text: Vec<Span> },
    Paragraph(Vec<Span>),
    ListItem { mark: String, text: Vec<Span> },
    Table { header: Vec<Vec<Span>>, rows: Vec<TableRow> },
    Image { alt: String, target: String },
    Code(String),
    Rule,
}

pub(crate) struct TableRow {
    pub(crate) cells: Vec<Vec<Span>>,
    pub(crate) search_anchor: String,
}

pub(crate) enum Span {
    Text(String),
    Code(String),
    Strong(String),
    Emphasis(String),
    Link { label: String, target: String },
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Link {
    Internal { path: &'static str, anchor: Option<String> },
    External(String),
    Unavailable,
}

pub(crate) struct SearchHit<'a> {
    pub(crate) path: &'static str,
    pub(crate) title: &'a str,
    pub(crate) anchor: Option<&'a str>,
    pub(crate) section: &'a str,
    pub(crate) excerpt: String,
}

impl Manual {
    pub(crate) fn bundled() -> &'static Self {
        static MANUAL: OnceLock<Manual> = OnceLock::new();
        MANUAL.get_or_init(|| Self { pages: PAGES.iter().map(|&(path, source)| parse_page(path, source)).collect() })
    }

    pub(crate) fn page(&self, path: &str) -> Option<&Page> {
        self.pages.iter().find(|page| page.path == path)
    }

    pub(crate) fn link(&self, path: &str, target: &str) -> Link {
        let scheme = target.split_once("://").map(|(scheme, _)| scheme);
        if scheme.is_some_and(|s| s.eq_ignore_ascii_case("http") || s.eq_ignore_ascii_case("https")) && !target.chars().any(char::is_control) {
            return Link::External(target.into());
        }
        let (target_path, fragment) = target.split_once('#').unwrap_or((target, ""));
        let Some(path) = paths::resolve(&format!("docs/manual/{path}"), target_path) else {
            return Link::Unavailable;
        };
        if let Some(path) = path.strip_prefix("docs/manual/") {
            return self.page(path).map_or(Link::Unavailable, |page| page.link(fragment));
        }
        if path.starts_with("docs/") || path.starts_with("crates/") {
            let Some(fragment) = paths::decode(fragment) else { return Link::Unavailable };
            return Link::External(repository_url(&path, &fragment));
        }
        Link::Unavailable
    }

    pub(crate) fn image(&self, path: &str, target: &str) -> Option<(&'static str, &'static [u8])> {
        let resolved = paths::resolve(&format!("docs/manual/{path}"), target)?;
        IMAGES.iter().copied().find(|(asset, _)| *asset == resolved)
    }

    pub(crate) fn search(&self, query: &str) -> Vec<SearchHit<'_>> {
        let query = query.to_lowercase();
        let terms: Vec<_> = query.split_whitespace().collect();
        if terms.is_empty() {
            return Vec::new();
        }
        let phrase = terms.join(" ");
        let mut hits = Vec::new();
        for page in &self.pages {
            hits.extend(page.sections.iter().filter_map(|section| section.find(page, &terms, &phrase)));
        }
        // Keep document order for equally relevant matches.
        hits.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
        // A long command catalogue can bury the only hands-on example. Keep the best
        // match first and surface the other kind of result near it when both exist.
        if let Some((_, first)) = hits.first() {
            let reference = first.path.starts_with("reference/");
            if let Some(other) = hits.iter().position(|(_, hit)| hit.path.starts_with("reference/") != reference)
                && other > 2
            {
                hits[2..=other].rotate_right(1);
            }
        }
        hits.into_iter().map(|(_, hit)| hit).collect()
    }
}

impl Page {
    fn link(&self, fragment: &str) -> Link {
        let anchor = if fragment.is_empty() {
            None
        } else {
            let Some(anchor) = paths::decode(fragment) else {
                return Link::Unavailable;
            };
            if !self.sections.iter().any(|section| section.anchor.as_deref() == Some(&anchor)) {
                return Link::Unavailable;
            }
            Some(anchor)
        };
        Link::Internal { path: self.path, anchor }
    }
}

pub(crate) fn online_page(path: &str) -> String {
    repository_url(&format!("docs/manual/{path}"), "")
}

fn repository_url(path: &str, fragment: &str) -> String {
    let mut url = format!("{}/blob/{REPOSITORY_REV}/{}", crate::links::GITHUB, url_component(path));
    if !fragment.is_empty() {
        url.push('#');
        url.push_str(&url_component(fragment));
    }
    url
}

/// Keep GitHub's path separators and escape UTF-8 and reserved URL characters.
fn url_component(text: &str) -> String {
    use std::fmt::Write as _;
    let mut result = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            result.push(char::from(byte));
        } else {
            let _ = write!(result, "%{byte:02X}");
        }
    }
    result
}

struct SearchSection {
    title: SearchText,
    anchor: Option<String>,
    chunks: Vec<SearchText>,
}

struct SearchText {
    text: String,
    folded: String,
}

impl SearchText {
    fn new(text: String) -> Self {
        let folded = text.to_lowercase();
        Self { text, folded }
    }
}

impl SearchSection {
    fn new(title: String, anchor: Option<String>) -> Self {
        Self { title: SearchText::new(title), anchor, chunks: Vec::new() }
    }

    fn find<'a>(&'a self, page: &'a Page, terms: &[&str], phrase: &str) -> Option<(u8, SearchHit<'a>)> {
        let title_match = terms.iter().all(|term| self.title.folded.contains(term));
        let body = self
            .chunks
            .iter()
            .filter_map(|chunk| {
                let matched = terms.iter().filter(|term| chunk.folded.contains(**term)).count();
                let covered = terms.iter().all(|term| chunk.folded.contains(term) || self.title.folded.contains(term));
                (covered && matched > 0).then_some(((chunk.folded.contains(phrase), matched), chunk))
            })
            .min_by_key(|(score, _)| std::cmp::Reverse(*score));
        let text = match (title_match, body) {
            (_, Some((_, body))) => body,
            (true, None) => &self.title,
            (false, None) => return None,
        };
        let score = match (title_match, self.title.folded.contains(phrase)) {
            (true, true) if self.title.folded == phrase => 5,
            (true, true) if self.title.text == page.title => 4,
            (true, true) => 3,
            (true, false) => 2,
            _ => u8::from(text.folded.contains(phrase)),
        };
        let section = &self.title.text;
        let hit = SearchHit { path: page.path, title: &page.title, anchor: self.anchor.as_deref(), section, excerpt: excerpt(text, terms) };
        Some((score, hit))
    }
}

fn excerpt(text: &SearchText, terms: &[&str]) -> String {
    let offset = terms.iter().filter_map(|term| text.folded.find(term)).min().unwrap_or_default();
    // Convert in the folded string first, since case folding can change UTF-8 byte lengths.
    let start = text.folded[..offset].chars().count().saturating_sub(24);
    let mut chars = text.text.chars().skip(start);
    let slice: String = chars.by_ref().take(120).collect();
    let before = if start > 0 { "…" } else { "" };
    let after = if chars.next().is_some() { "…" } else { "" };
    format!("{before}{slice}{after}")
}

fn sections(path: &str, blocks: &[Block]) -> Vec<SearchSection> {
    let mut sections = Vec::new();
    let mut current = SearchSection::new(path.to_owned(), None);
    for block in blocks {
        match block {
            Block::Heading { anchor, text, .. } => {
                if current.anchor.is_some() || !current.chunks.is_empty() {
                    sections.push(current);
                }
                current = SearchSection::new(span_text(text), Some(anchor.clone()));
            }
            Block::Paragraph(spans) | Block::ListItem { text: spans, .. } => current.chunks.push(SearchText::new(span_text(spans))),
            Block::Image { alt, .. } => current.chunks.push(SearchText::new(alt.clone())),
            Block::Code(code) => current.chunks.push(SearchText::new(code.clone())),
            Block::Table { rows, .. } => {
                for row in rows {
                    let text = row.cells.iter().map(|cell| span_text(cell)).collect::<Vec<_>>().join(" · ");
                    if path.starts_with("reference/") {
                        // A hit in a long reference table must take the reader to the matching row.
                        let title = row.cells.first().map_or_else(String::new, |cell| span_text(cell));
                        let mut entry = SearchSection::new(title, Some(row.search_anchor.clone()));
                        entry.chunks.push(SearchText::new(text));
                        sections.push(entry);
                    } else {
                        current.chunks.push(SearchText::new(text));
                    }
                }
            }
            Block::Rule => (),
        }
    }
    sections.push(current);
    sections
}

fn span_text(spans: &[Span]) -> String {
    spans
        .iter()
        .map(|span| match span {
            Span::Text(text) | Span::Code(text) | Span::Strong(text) | Span::Emphasis(text) => text.as_str(),
            Span::Link { label, .. } => label.as_str(),
        })
        .collect()
}

fn parse_page(path: &'static str, source: &str) -> Page {
    let mut parser = PageParser { events: Parser::new_ext(source, Options::ENABLE_TABLES).peekable(), blocks: Vec::new(), anchors: HashSet::new() };
    parser.read_blocks(None);
    let title = parser
        .blocks
        .iter()
        .find_map(|block| match block {
            Block::Heading { level: 1, text, .. } => Some(span_text(text)),
            _ => None,
        })
        .unwrap_or_else(|| path.to_owned());
    let sections = sections(path, &parser.blocks);
    Page { path, title, blocks: parser.blocks, sections }
}

type Markdown<'a> = Peekable<Parser<'a>>;

struct PageParser<'a> {
    events: Markdown<'a>,
    blocks: Vec<Block>,
    anchors: HashSet<String>,
}

impl PageParser<'_> {
    fn read_blocks(&mut self, end: Option<TagEnd>) {
        while let Some(event) = self.events.next() {
            match event {
                Event::End(tag) if Some(tag) == end => break,
                Event::Start(Tag::Heading { level, .. }) => {
                    let text = spans(read_inlines(&mut self.events, TagEnd::Heading(level)));
                    let anchor = unique_anchor(&mut self.anchors, &span_text(&text));
                    self.blocks.push(Block::Heading { level: level as u8, anchor, text });
                }
                Event::Start(Tag::Paragraph) => {
                    let inlines = read_inlines(&mut self.events, TagEnd::Paragraph);
                    self.paragraph(inlines);
                }
                Event::Start(Tag::List(first)) => self.list(first, 0),
                Event::Start(Tag::Table(_)) => self.table(),
                Event::Start(Tag::CodeBlock(_)) => {
                    let code = text_until(&mut self.events, TagEnd::CodeBlock);
                    self.blocks.push(Block::Code(code.trim_end_matches('\n').into()));
                }
                Event::Start(Tag::BlockQuote(_)) => self.read_blocks(Some(TagEnd::BlockQuote(None))),
                Event::Rule => self.blocks.push(Block::Rule),
                _ => (),
            }
        }
    }

    fn paragraph(&mut self, inlines: Vec<Inline>) {
        let mut text = Vec::new();
        for inline in inlines {
            match inline {
                Inline::Span(span) => text.push(span),
                Inline::Image { alt, target } => {
                    if !text.is_empty() {
                        self.blocks.push(Block::Paragraph(std::mem::take(&mut text)));
                    }
                    self.blocks.push(Block::Image { alt, target });
                }
            }
        }
        if !text.is_empty() {
            self.blocks.push(Block::Paragraph(text));
        }
    }

    fn list(&mut self, mut first: Option<u64>, depth: usize) {
        while let Some(event) = self.events.next() {
            match event {
                Event::End(TagEnd::List(_)) => break,
                Event::Start(Tag::Item) => {
                    let prefix = "  ".repeat(depth);
                    let mark = first.map_or_else(|| format!("{prefix}•"), |number| format!("{prefix}{number}."));
                    first = first.map(|number| number.saturating_add(1));
                    let text = spans(inline_events(&mut self.events, |event| matches!(event, Event::Start(Tag::List(_)) | Event::End(TagEnd::Item))));
                    self.blocks.push(Block::ListItem { mark, text });
                    self.finish_item(depth);
                }
                _ => (),
            }
        }
    }

    fn finish_item(&mut self, depth: usize) {
        while let Some(event) = self.events.next() {
            match event {
                Event::End(TagEnd::Item) => break,
                Event::Start(Tag::List(first)) => self.list(first, depth + 1),
                Event::Start(Tag::Paragraph) => {
                    let inlines = read_inlines(&mut self.events, TagEnd::Paragraph);
                    self.paragraph(inlines);
                }
                _ => (),
            }
        }
    }

    fn table(&mut self) {
        let mut header = Vec::new();
        let mut rows = Vec::new();
        while let Some(event) = self.events.next() {
            match event {
                Event::End(TagEnd::Table) => break,
                Event::Start(Tag::TableHead) => header = self.table_row(TagEnd::TableHead),
                Event::Start(Tag::TableRow) => {
                    rows.push(TableRow { cells: self.table_row(TagEnd::TableRow), search_anchor: format!("~row-{}-{}", self.blocks.len(), rows.len()) })
                }
                _ => (),
            }
        }
        self.blocks.push(Block::Table { header, rows });
    }

    fn table_row(&mut self, end: TagEnd) -> Vec<Vec<Span>> {
        let mut row = Vec::new();
        while let Some(event) = self.events.next() {
            match event {
                Event::End(tag) if tag == end => break,
                Event::Start(Tag::TableCell) => row.push(spans(read_inlines(&mut self.events, TagEnd::TableCell))),
                _ => (),
            }
        }
        row
    }
}

fn unique_anchor(anchors: &mut HashSet<String>, heading: &str) -> String {
    let base: String = heading
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            '_' | '-' => Some(c),
            c if c.is_alphanumeric() => Some(c),
            _ => None,
        })
        .collect();
    if anchors.insert(base.clone()) {
        return base;
    }
    for suffix in 1.. {
        let candidate = format!("{base}-{suffix}");
        if anchors.insert(candidate.clone()) {
            return candidate;
        }
    }
    base
}

enum Inline {
    Span(Span),
    Image { alt: String, target: String },
}

fn spans(inlines: Vec<Inline>) -> Vec<Span> {
    inlines
        .into_iter()
        .map(|inline| match inline {
            Inline::Span(span) => span,
            Inline::Image { alt, .. } => Span::Text(alt),
        })
        .collect()
}

fn read_inlines(events: &mut Markdown<'_>, end: TagEnd) -> Vec<Inline> {
    let result = inline_events(events, |event| matches!(event, Event::End(tag) if *tag == end));
    events.next();
    result
}

#[derive(Default)]
struct InlineStyle {
    strong: usize,
    emphasis: usize,
    html_code: bool,
}

impl InlineStyle {
    fn update(&mut self, event: Event<'_>) {
        match event {
            Event::Start(Tag::Strong) => self.strong += 1,
            Event::End(TagEnd::Strong) => self.strong = self.strong.saturating_sub(1),
            Event::Start(Tag::Emphasis) => self.emphasis += 1,
            Event::End(TagEnd::Emphasis) => self.emphasis = self.emphasis.saturating_sub(1),
            // The generated command reference uses HTML code elements with escaped pipes.
            Event::InlineHtml(tag) if tag.as_ref() == "<code>" => self.html_code = true,
            Event::InlineHtml(tag) if tag.as_ref() == "</code>" => self.html_code = false,
            _ => (),
        }
    }

    fn text(&self, value: String) -> Span {
        if self.html_code {
            Span::Code(value)
        } else if self.strong != 0 {
            Span::Strong(value)
        } else if self.emphasis != 0 {
            Span::Emphasis(value)
        } else {
            Span::Text(value)
        }
    }
}

fn inline_events(events: &mut Markdown<'_>, stop: impl Fn(&Event<'_>) -> bool) -> Vec<Inline> {
    let mut inlines = Vec::new();
    let mut style = InlineStyle::default();
    while events.peek().is_some_and(|event| !stop(event)) {
        let Some(event) = events.next() else { break };
        let inline = match event {
            Event::Text(text) => Inline::Span(style.text(text.into_string())),
            Event::Code(text) => Inline::Span(Span::Code(text.into_string())),
            Event::SoftBreak => Inline::Span(style.text(" ".into())),
            Event::HardBreak => Inline::Span(style.text("\n".into())),
            Event::Start(Tag::Link { dest_url, .. }) => {
                let label = text_until(events, TagEnd::Link);
                Inline::Span(Span::Link { label, target: dest_url.into_string() })
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                let alt = text_until(events, TagEnd::Image);
                Inline::Image { alt, target: dest_url.into_string() }
            }
            event => {
                style.update(event);
                continue;
            }
        };
        inlines.push(inline);
    }
    inlines
}

fn text_until(events: &mut Markdown<'_>, end: TagEnd) -> String {
    let mut text = String::new();
    for event in events {
        match event {
            Event::End(tag) if tag == end => break,
            Event::Text(value) | Event::Code(value) => text.push_str(&value),
            Event::SoftBreak => text.push(' '),
            Event::HardBreak => text.push('\n'),
            _ => (),
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::{Block, IMAGES, Link, Manual, PAGES, REPOSITORY_REV, Span, parse_page, span_text};
    use pulldown_cmark::{Event, Options, Parser, Tag};

    #[test]
    fn bundled_manual_preserves_local_links_and_images() {
        let manual = Manual::bundled();
        for &(path, markdown) in PAGES {
            for event in Parser::new_ext(markdown, Options::ENABLE_TABLES) {
                match event {
                    Event::Start(Tag::Link { dest_url, .. }) => {
                        assert_ne!(manual.link(path, &dest_url), Link::Unavailable, "{path}: {dest_url}");
                    }
                    Event::Start(Tag::Image { dest_url, .. }) => {
                        let (_, bytes) = manual.image(path, &dest_url).expect("manual image is bundled");
                        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "{path}: {dest_url}");
                    }
                    _ => (),
                }
            }
        }
        assert!(IMAGES.iter().any(|(path, _)| path.starts_with("docs/architecture/images/")));
        assert!(IMAGES.iter().any(|(path, _)| path.starts_with("docs/manual/images/")));
    }

    #[test]
    fn headings_and_command_table_rows_are_searchable_offline() {
        let manual = Manual::bundled();
        let headings = manual.search("復旧の版から開く");
        assert!(
            headings.iter().any(|hit| {
                hit.path == "project-and-media.md" && hit.anchor == Some("復旧の版から開く") && hit.section == "復旧の版から開く"
            })
        );
        let rows = manual.search("CLIP.SPEEDDURATION");
        assert!(rows.iter().any(|hit| {
            hit.path == "reference/engine.md"
                && hit.anchor.is_some_and(|a| a.starts_with("~row-"))
                && hit.section == "clip.speedDuration"
                && hit.excerpt.contains("clip.speedDuration")
        }));
        assert!(manual.search("   ").is_empty());
        for query in ["字幕", "トリム"] {
            let hits = manual.search(query);
            assert!(hits.iter().take(3).any(|hit| hit.path.starts_with("reference/")), "{query}: reference");
            assert!(hits.iter().take(3).any(|hit| !hit.path.starts_with("reference/")), "{query}: guide");
        }
    }

    #[test]
    fn japanese_fragments_and_repository_references_resolve_without_local_files() {
        let manual = Manual::bundled();
        let fragment = super::url_component("ファイル");
        assert_eq!(manual.link("reference/menus.md", &format!("#{fragment}")), Link::Internal { path: "reference/menus.md", anchor: Some("ファイル".into()) });
        let path = "../../specs/editing/端のトリム/design.md";
        let Link::External(url) = manual.link("reference/editing.md", path) else {
            panic!("specification should open the matching repository revision");
        };
        assert!(url.contains(&format!("/blob/{REPOSITORY_REV}/docs/specs/editing/")));
        assert!(url.ends_with("/%E7%AB%AF%E3%81%AE%E3%83%88%E3%83%AA%E3%83%A0/design.md"));
        for target in ["../../../../outside.md", "%2Fetc/passwd", "file:///etc/passwd", "javascript:alert(0)", "README.md#missing"] {
            assert_eq!(manual.link("README.md", target), Link::Unavailable, "{target}");
        }
    }

    #[test]
    fn markdown_keeps_link_and_table_content_in_native_blocks() {
        let page = parse_page(
            "test.md",
            "# 操作

**まず[準備](README.md)します。**

1. 手順

| 名前 | 引数 |
| --- | --- |
| `clip.test` | <code>str&#124;id</code> |

```sh
example --flag
```
",
        );
        assert!(page.blocks.iter().any(|block| matches!(block, Block::Paragraph(spans) if spans.iter().any(|span|
            matches!(span, Span::Link { label, target } if label == "準備" && target == "README.md")))));
        assert!(page.blocks.iter().any(|block| matches!(block, Block::ListItem { mark, text } if mark == "1." && span_text(text) == "手順")));
        assert!(page.blocks.iter().any(|block| matches!(block, Block::Table { rows, .. } if span_text(&rows[0].cells[1]) == "str|id")));
        assert!(page.blocks.iter().any(|block| matches!(block, Block::Code(code) if code == "example --flag")));
    }
}
