//! The key cheat sheet (`app.keyCheatSheet`, Help ▸ Key Cheat Sheet, `?`): the everyday keys of
//! the current key set, by task (`docs/architecture/editor-ux.md`, #49).
//!
//! The rows come from the live bindings each pass, so a key changed in Keyboard Shortcuts… or a
//! loaded preset shows at once; a command without a key is left out. The field at the top filters
//! by command name, key and the everyday words of the command search. ↓ and ↑ move egui's focus
//! from the field through the rows (in reading order, column by column); Return runs the focused
//! row (from the field: the first row of a filtered sheet), and on a row's pencil opens Keyboard Shortcuts… on that
//! command. Escape, a click outside, or the sheet's own key with the field empty closes it, and
//! the panel and widget that had focus before get it back.

mod draw;

use egui::{Key, Modifiers};
use serde_json::json;

use crate::FilmcraftApp;
use crate::dock::PanelKind;

/// The command that opens and closes the sheet.
pub const COMMAND: &str = "app.keyCheatSheet";
/// Its default key, `?` on US and Japanese layouts: free application-wide and in every panel in the
/// default key set and in the Premiere Pro compatible one.
pub const DEFAULT_KEYS: &str = "Shift+/";

/// The tasks the sheet groups its rows by, in reading order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Playback,
    Marks,
    Editing,
    Tools,
    File,
    Panels,
    Find,
}

impl Group {
    /// The group's heading in the interface language.
    pub fn title(self) -> &'static str {
        match self {
            Group::Playback => tl!("Playback and Navigation"),
            Group::Marks => tl!("In, Out and Markers"),
            Group::Editing => tl!("Editing"),
            Group::Tools => tl!("Tools"),
            Group::File => tl!("File"),
            Group::Panels => tl!("Panel Keys"),
            Group::Find => tl!("Find"),
        }
    }

    const ALL: [Group; 7] = [Group::Playback, Group::Marks, Group::Editing, Group::Tools, Group::File, Group::Panels, Group::Find];
}

/// The group a command is listed under; None = the sheet leaves it out.
pub fn group_of(id: &str) -> Option<Group> {
    if matches!(id, COMMAND | crate::command_search::COMMAND | crate::menus::MANUAL_COMMAND | "app.keyboardShortcuts") {
        return Some(Group::Find);
    }
    let starts = |prefixes: &[&str]| prefixes.iter().any(|p| id.starts_with(p));
    Some(if starts(&["markers."]) {
        Group::Marks
    } else if starts(&["playback.", "playhead.", "view.zoom", "sequence.goTo"]) {
        Group::Playback
    } else if starts(&["tool."]) {
        Group::Tools
    } else if starts(&[
        "edit.",
        "trim.",
        "clip.",
        "sequence.addEdit",
        "sequence.lift",
        "sequence.extract",
        "sequence.apply",
        "source.insert",
        "source.overwrite",
    ]) {
        Group::Editing
    } else if starts(&["file.", "mode."]) {
        Group::File
    } else if starts(&["window."]) {
        Group::Panels
    } else {
        return None;
    })
}

/// One key of a row: as this OS writes it, canonical, and the panel it is limited to (translated).
#[derive(Clone, Debug, PartialEq)]
pub struct Chip {
    pub text: String,
    pub keys: String,
    pub panel: Option<String>,
}

/// A command and its current keys.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: String,
    /// The name in the interface language.
    pub label: String,
    english: String,
    /// Application-wide keys first.
    pub chips: Vec<Chip>,
}

impl Row {
    /// What assistive technology reads: the keys, then the command, as the row shows them.
    pub fn spoken(&self) -> String {
        let keys: Vec<String> = self.chips.iter().map(|c| c.panel.as_ref().map_or_else(|| c.text.clone(), |p| format!("{} ({p})", c.text))).collect();
        format!("{} {}", keys.join(", "), self.label)
    }

    fn matches(&self, query: &str) -> bool {
        let q = query.trim();
        q.is_empty()
            || [self.english.as_str(), self.label.as_str()]
                .into_iter()
                .chain(crate::command_search::aliases(&self.id).iter().copied())
                .any(|t| crate::i18n::matches_query(t, q))
            || self.chips.iter().any(|c| [c.text.as_str(), c.keys.as_str()].into_iter().any(|t| crate::i18n::matches_query(t, q)))
    }
}

/// A group and its rows.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub group: Group,
    pub rows: Vec<Row>,
}

/// The sheet for `query`, from the current key set: each group with its commands that have a key
/// and match, in registry order; empty groups are left out.
pub fn sections(app: &FilmcraftApp, query: &str) -> Vec<Section> {
    let shortcuts = &app.session.shortcuts;
    let mut out: Vec<Section> = Group::ALL.into_iter().map(|group| Section { group, rows: Vec::new() }).collect();
    for c in shortcuts.commands() {
        let Some(group) = group_of(&c.id) else { continue };
        let mut bindings = shortcuts.for_command(&c.id);
        if bindings.is_empty() {
            continue;
        }
        bindings.sort_by_key(|b| b.panel.is_some());
        let chips = bindings
            .into_iter()
            .map(|b| Chip {
                text: crate::menus::shortcut_text(&b.keys),
                keys: b.keys.clone(),
                panel: b.panel.as_deref().map(|p| crate::i18n::t(p).to_string()),
            })
            .collect();
        let row = Row { label: crate::i18n::t(&c.label).to_string(), english: c.label, id: c.id, chips };
        if row.matches(query)
            && let Some(s) = out.iter_mut().find(|s| s.group == group)
        {
            s.rows.push(row);
        }
    }
    out.retain(|s| !s.rows.is_empty());
    out
}

// ---------------------------------------------------------------- state

/// What has (or is to get) egui's focus inside the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Field,
    /// A row, by its place in reading order.
    Row(usize),
    /// A row's pencil (Keyboard Shortcuts… on that command).
    Change(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Up,
    Down,
    Activate,
    Close,
}

/// The open sheet.
#[derive(Clone, Debug)]
pub struct Open {
    pub query: String,
    /// The panel that had focus when the sheet opened.
    panel: Option<PanelKind>,
    /// The widget that had egui's focus then.
    egui_focus: Option<egui::Id>,
    /// Where egui's focus goes on the next pass.
    request: Option<Target>,
    /// An input method is composing: Return, Escape and the arrows are its keys.
    composing: bool,
    pending: Vec<Action>,
}

/// Open the sheet, remembering where the focus was; when it is open, close it.
pub fn toggle(app: &mut FilmcraftApp, ctx: &egui::Context) {
    if let Some(open) = app.ui.key_sheet.take() {
        give_focus_back(app, ctx, &open);
        return;
    }
    let egui_focus = ctx.memory(|m| m.focused()).filter(|id| *id != draw::field_id());
    app.ui.key_sheet =
        Some(Open { query: String::new(), panel: Some(app.ui.focused), egui_focus, request: Some(Target::Field), composing: false, pending: Vec::new() });
    ctx.request_repaint();
}

pub(crate) fn dismiss(app: &mut FilmcraftApp, ctx: &egui::Context) {
    if let Some(open) = app.ui.key_sheet.take() {
        give_focus_back(app, ctx, &open);
    }
}

/// While the sheet is open, take the keys that move, run and close from this pass's input, before
/// the shortcuts and panels see them. True = the sheet is open (no shortcut runs).
pub(crate) fn take_keys(app: &mut FilmcraftApp, ctx: &egui::Context) -> bool {
    let own: Vec<(Modifiers, Key)> = app.bindings.iter().filter(|b| b.2 == COMMAND && b.3.is_none()).map(|b| (b.0, b.1)).collect();
    let Some(open) = app.ui.key_sheet.as_mut() else { return false };
    ctx.input_mut(|i| {
        for e in &i.events {
            if let egui::Event::Ime(ime) = e {
                open.composing = matches!(ime, egui::ImeEvent::Preedit { text, .. } if !text.is_empty());
            }
        }
        if open.composing {
            return;
        }
        let mut push = |n: usize, a: Action| open.pending.extend(std::iter::repeat_n(a, n));
        push(i.count_and_consume_key(Modifiers::NONE, Key::ArrowUp), Action::Up);
        push(i.count_and_consume_key(Modifiers::NONE, Key::ArrowDown), Action::Down);
        push(i.count_and_consume_key(Modifiers::NONE, Key::Enter).min(1), Action::Activate);
        push(i.count_and_consume_key(Modifiers::NONE, Key::Escape).min(1), Action::Close);
        // the sheet's own key closes it, unless the field has text to type into
        if open.query.trim().is_empty() && take_own_key(i, &own) {
            i.events.retain(|e| !matches!(e, egui::Event::Text(_)));
            push(1, Action::Close);
        }
    });
    true
}

fn take_own_key(i: &mut egui::InputState, own: &[(Modifiers, Key)]) -> bool {
    let mut hit = false;
    i.events.retain(|e| match e {
        egui::Event::Key { key, modifiers, pressed: true, .. } if own.iter().any(|(m, k)| k == key && crate::menus::chord_held(*modifiers, *key, *m)) => {
            hit = true;
            false
        }
        _ => true,
    });
    hit
}

/// What the sheet does this pass.
enum Outcome {
    Run(usize),
    Change(usize),
    Close,
}

/// Draw the open sheet and act on its keys and clicks.
pub fn show(app: &mut FilmcraftApp, ctx: &egui::Context) {
    let Some(mut open) = app.ui.key_sheet.take() else { return };
    let sections = sections(app, &open.query);
    let layout = draw::Layout::new(ctx, &sections);
    let ids: Vec<&str> = layout.order.iter().map(|&(s, r)| sections[s].rows[r].id.as_str()).collect();
    let mut at = focused(ctx, &ids);
    let mut outcome = None;
    for a in std::mem::take(&mut open.pending) {
        let last = ids.len().saturating_sub(1);
        let next = match (a, at) {
            (Action::Up, Target::Row(0) | Target::Change(0)) => Some(Target::Field),
            (Action::Up, Target::Row(i) | Target::Change(i)) => Some(Target::Row(i - 1)),
            (Action::Down, Target::Field) if !ids.is_empty() => Some(Target::Row(0)),
            (Action::Down, Target::Row(i) | Target::Change(i)) => Some(Target::Row((i + 1).min(last))),
            (Action::Activate, Target::Change(i)) => {
                outcome = Some(Outcome::Change(i));
                None
            }
            (Action::Activate, Target::Row(i)) => {
                outcome = Some(Outcome::Run(i));
                None
            }
            (Action::Activate, Target::Field) if !ids.is_empty() && !open.query.trim().is_empty() => {
                outcome = Some(Outcome::Run(0));
                None
            }
            (Action::Close, _) => {
                outcome = Some(Outcome::Close);
                None
            }
            _ => None,
        };
        if let Some(t) = next {
            at = t;
            open.request = Some(t);
        }
    }
    let shown = draw::sheet(app, ctx, &mut open, &sections, &layout, at);
    let outcome =
        outcome.or(shown.clicked.map(|(i, change)| if change { Outcome::Change(i) } else { Outcome::Run(i) })).or(shown.outside.then_some(Outcome::Close));
    match outcome {
        None => app.ui.key_sheet = Some(open),
        Some(Outcome::Close) => give_focus_back(app, ctx, &open),
        Some(Outcome::Run(i)) => {
            give_focus_back(app, ctx, &open);
            let id = ids[i].to_string();
            if id != COMMAND
                && let Err(e) = crate::menus::invoke(app, ctx, &id, json!({}))
            {
                app.ui.status = e;
            }
            ctx.request_repaint();
        }
        Some(Outcome::Change(i)) => {
            give_focus_back(app, ctx, &open);
            crate::panels::shortcuts_dialog::open_for(app, ids[i]);
            ctx.request_repaint();
        }
    }
}

/// Where egui's focus is inside the sheet now; anywhere else counts as the field.
fn focused(ctx: &egui::Context, ids: &[&str]) -> Target {
    let Some(f) = ctx.memory(|m| m.focused()) else { return Target::Field };
    ids.iter()
        .enumerate()
        .find_map(|(i, id)| if f == draw::row_id(id) { Some(Target::Row(i)) } else { (f == draw::change_id(id)).then_some(Target::Change(i)) })
        .unwrap_or(Target::Field)
}

/// The panel and the widget that had focus before the sheet get it back.
fn give_focus_back(app: &mut FilmcraftApp, ctx: &egui::Context, open: &Open) {
    if let Some(panel) = open.panel {
        app.ui.focused = panel;
    }
    ctx.memory_mut(|m| {
        if let Some(f) = m.focused() {
            m.surrender_focus(f);
        }
        if let Some(id) = open.egui_focus {
            m.request_focus(id);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, label: &str, keys: &[&str]) -> Row {
        let chips = keys.iter().map(|k| Chip { text: crate::menus::shortcut_text(k), keys: (*k).into(), panel: None }).collect();
        Row { id: id.into(), label: label.into(), english: label.into(), chips }
    }

    #[test]
    fn the_filter_reads_names_keys_and_everyday_words() {
        let split = row("sequence.addEdit", "Add Edit", &["Cmd+K"]);
        assert!(split.matches("add"));
        assert!(split.matches("カット"), "an everyday word of the command search");
        assert!(split.matches("cmd+k"), "the key as written in canonical notation");
        assert!(split.matches(&crate::menus::shortcut_text("Cmd+K")), "the key as this OS writes it");
        assert!(!split.matches("razor"));
    }

    #[test]
    fn rows_are_spoken_key_first() {
        let r = row("tool.razor", "Razor Tool", &["C"]);
        assert!(r.spoken().starts_with('C') && r.spoken().ends_with("Razor Tool"), "{}", r.spoken());
    }
}
