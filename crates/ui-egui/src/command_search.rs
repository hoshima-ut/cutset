//! The command search (`app.commandSearch`, Cmd+Shift+P, also Cmd+J): find any command by its
//! name and run it the way its menu does (`docs/architecture/editor-ux.md`, 命令を探す入口).
//!
//! The field keeps egui's focus while the search is open; ↑↓ move the selection in the list under
//! it, Return runs the selected command and closes, Cmd+Return runs it and stays open, Escape
//! closes. A command runs through [`crate::menus::invoke`] with the panel that had focus before as
//! its context, and that panel gets the focus back. A command that cannot run now is listed after
//! the others with the reason, and Return does not run it. A command that needs one typed value
//! asks for it in a second stage of the search ([`crate::command_args`]): Return runs it with the
//! value, Escape goes back to the list.

use std::cmp::Reverse;

use egui::accesskit::Role;
use egui::{Align2, Key, Modifiers, Rect, Sense, Stroke, StrokeKind, UiBuilder, pos2, vec2};
use filmcraft_engine::settings::RECENT_COMMANDS;
use serde_json::json;

use crate::FilmcraftApp;
use crate::command_args::{self, Arg};
use crate::dock::PanelKind;
use crate::theme::Tokens;

/// The command that opens the search.
pub const COMMAND: &str = "app.commandSearch";
/// Its second default key, beside `Cmd+Shift+P` (free in every built-in key set).
pub const ALIAS_KEYS: &str = "Cmd+J";

const WIDTH: f32 = 560.0;
const TOP: f32 = 72.0;
const ROW_H: f32 = 30.0;
const ROW_WITH_REASON_H: f32 = 44.0;
const LIST_H: f32 = 380.0;
/// Rows drawn for one query: the best matches; typing more narrows them.
const MAX_ROWS: usize = 60;

/// UI commands that take parameters a search cannot supply.
const NEEDS_ARGUMENTS: &[&str] = &[
    "window.dockAction",
    "window.dockPanel",
    "window.floatPanel",
    "window.closePanel",
    "export.preview.seek",
    "view.guideTemplates.apply",
    "view.guideTemplates.delete",
];

/// The open search.
#[derive(Clone, Debug, Default)]
pub struct Open {
    pub query: String,
    /// Index into the listed rows.
    pub selected: usize,
    /// The panel that had focus when the search opened.
    panel: Option<PanelKind>,
    /// The widget that had egui's focus then.
    egui_focus: Option<egui::Id>,
    /// The field asks for egui's focus on the next pass.
    focus_field: bool,
    /// An input method is composing: Return, Escape and the arrows are its keys.
    composing: bool,
    pending: Vec<Action>,
    /// The selection moved by key: the list scrolls to it.
    reveal: bool,
    /// The chosen command asking for its value.
    stage: Option<Stage>,
}

/// The argument stage: the chosen command, the value typed so far, and why it did not run.
#[derive(Clone, Debug)]
struct Stage {
    item: Item,
    arg: Arg,
    text: String,
    error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Up,
    Down,
    Run { keep_open: bool },
    Close,
}

/// A command as the search lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: String,
    /// The name in the interface language.
    pub label: String,
    /// The English name.
    pub english: String,
    /// The menu path in the interface language (empty when the command is in no menu).
    pub path: String,
    /// The current key in this OS's notation, with the panel it is limited to.
    pub keys: Option<String>,
    /// Why it cannot run now (translated); None = it can run.
    pub unavailable: Option<String>,
    /// The one value it asks for before it runs (the argument stage).
    pub argument: Option<Arg>,
}

// ---------------------------------------------------------------- matching

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Tier {
    /// The query's letters in order, with gaps.
    Scattered,
    /// The query as one run inside a word.
    Contiguous,
    /// The query as one run from the start of a word.
    WordStart,
}

/// Fold for matching: lowercase, katakana as hiragana. Each char carries whether it starts a word
/// (after a space or punctuation, or a camelCase hump in an id).
fn fold(text: &str) -> Vec<(char, bool)> {
    let mut out = Vec::with_capacity(text.len());
    let mut prev: Option<char> = None;
    for c in text.chars() {
        let start = prev.is_none_or(|p| !p.is_alphanumeric() || (p.is_lowercase() && c.is_uppercase()));
        for (i, l) in hiragana(c).to_lowercase().enumerate() {
            out.push((l, start && i == 0));
        }
        prev = Some(c);
    }
    out
}

fn hiragana(c: char) -> char {
    if ('\u{30A1}'..='\u{30F6}').contains(&c) { char::from_u32(c as u32 - 0x60).unwrap_or(c) } else { c }
}

fn tier(text: &[(char, bool)], query: &[char], compact: &[char]) -> Option<Tier> {
    if query.is_empty() {
        return None;
    }
    let mut contiguous = false;
    for start in 0..=text.len().saturating_sub(query.len()) {
        let Some(run) = text.get(start..start + query.len()) else { break };
        if run.iter().map(|x| x.0).eq(query.iter().copied()) {
            if run[0].1 {
                return Some(Tier::WordStart);
            }
            contiguous = true;
        }
    }
    if contiguous {
        return Some(Tier::Contiguous);
    }
    let mut rest = text.iter().map(|x| x.0);
    compact.iter().all(|c| rest.any(|t| t == *c)).then_some(Tier::Scattered)
}

/// How well `item` matches: the best tier over its names, its menu path and its id; a match in a
/// name beats the same match in the path or the id.
/// Everyday editing words a command is also found by: the names editors say out loud, in Japanese
/// and English, besides the menu label. Generic craft vocabulary, not another product's wording.
pub fn aliases(id: &str) -> &'static [&'static str] {
    match id {
        crate::menus::MANUAL_COMMAND => &["help", "guide", "ヘルプ", "マニュアル", "使い方", "はじめての動画編集"],
        "sequence.addEdit" => &["カット", "切る", "分割", "cut", "split"],
        "sequence.addEditAllTracks" => &["全トラックでカット", "cut all tracks"],
        "edit.rippleDelete" => &["詰めて削除", "リップル削除", "ripple delete", "close gap"],
        "sequence.lift" => &["持ち上げ", "抜き取り", "lift"],
        "sequence.extract" => &["抜き出し", "詰めて抜く", "extract"],
        "clip.speedDuration" => &["速度", "スピード", "スロー", "早送り", "speed", "slow motion", "duration"],
        "clip.audioGain" => &["音量", "ゲイン", "volume", "gain"],
        "markers.markIn" => &["イン点", "in point"],
        "markers.markOut" => &["アウト点", "out point"],
        "sequence.matchFrame" => &["元素材を開く", "match frame"],
        "file.exportMedia" => &["書き出し", "エクスポート", "レンダリング", "export", "render"],
        "media.linkMedia" => &["再リンク", "リンク切れ", "relink", "offline"],
        "playhead.set" => &["タイムコードへ移動", "移動", "go to timecode", "jump to"],
        "trim.applyDefaultTransition" => &["ディゾルブ", "トランジション", "クロスフェード", "dissolve", "transition", "crossfade"],
        "transcript.removePauses" => &["無音", "間を詰める", "silence", "pauses"],
        _ => &[],
    }
}

fn score(item: &Item, query: &[char], compact: &[char]) -> Option<(Tier, bool)> {
    let names = [item.label.as_str(), item.english.as_str()]
        .into_iter()
        .chain(aliases(&item.id).iter().copied())
        .filter_map(|t| tier(&fold(t), query, compact))
        .max()
        .map(|t| (t, true));
    let others = [&item.path, &item.id].into_iter().filter_map(|t| tier(&fold(t), query, compact)).max().map(|t| (t, false));
    names.max(others)
}

/// The order `items` are listed in for `query`: the better match first (a word start, a run inside
/// a word, scattered letters); among equal matches the commands that can run, then the more
/// recently run. A command that cannot run thus goes after the ones that can, but its own name
/// typed in full is not buried under scattered-letter matches. An empty query lists the recent
/// commands, newest first.
pub fn ranked(items: &[Item], query: &str, recent: &[String]) -> Vec<usize> {
    let recency = |i: usize| recent.iter().position(|r| *r == items[i].id).unwrap_or(usize::MAX);
    let query: Vec<char> = fold(query.trim()).into_iter().map(|x| x.0).collect();
    if query.is_empty() {
        let mut shown: Vec<usize> = recent.iter().filter_map(|r| items.iter().position(|it| it.id == *r)).take(RECENT_COMMANDS).collect();
        shown.sort_by_key(|&i| items[i].unavailable.is_some());
        return shown;
    }
    let compact: Vec<char> = query.iter().copied().filter(|c| !c.is_whitespace()).collect();
    let mut found: Vec<(usize, (Tier, bool))> = items.iter().enumerate().filter_map(|(i, it)| score(it, &query, &compact).map(|s| (i, s))).collect();
    found.sort_by_key(|&(i, s)| (Reverse(s), items[i].unavailable.is_some(), recency(i), i));
    found.into_iter().map(|(i, _)| i).collect()
}

// ---------------------------------------------------------------- catalog

/// Every command the search offers, as the menus show them now.
pub fn catalog(app: &FilmcraftApp) -> Vec<Item> {
    let mut items: Vec<Item> = Vec::new();
    for it in crate::menus::menu_items(app) {
        if it.id == COMMAND || items.iter().any(|x| x.id == it.id) {
            continue;
        }
        let unavailable = (!it.enabled).then(|| reason(app, &it.id).unwrap_or_else(|| tl!("Not available now").to_string()));
        let path: Vec<&str> = it.path.iter().map(|p| crate::i18n::t(p)).collect();
        let english = english(&it.id).map_or_else(|| it.label.clone(), str::to_string);
        items.push(Item { id: it.id, label: it.label, english, path: path.join(" ▸ "), keys: None, unavailable, argument: None });
    }
    for c in app.session.shortcuts.commands() {
        if c.id == COMMAND || items.iter().any(|x| x.id == c.id) {
            continue;
        }
        let argument = engine_argument(&c.id);
        let unavailable = if NEEDS_ARGUMENTS.contains(&c.id.as_str()) { Some(tl!("Needs arguments").to_string()) } else { reason(app, &c.id) };
        let path: Vec<&str> = c.menu.iter().map(|p| crate::i18n::t(p)).collect();
        let label = crate::i18n::t(&c.label).to_string();
        items.push(Item { label, english: c.label, id: c.id, path: path.join(" ▸ "), keys: None, unavailable, argument });
    }
    // engine commands that only run with parameters given: one typed value is asked for in the
    // search; the others are listed, never run from here
    for c in filmcraft_engine::command_specs() {
        if !c.journal || c.id.starts_with("shortcuts.") || c.id.starts_with("prefs.") || items.iter().any(|x| x.id == c.id) {
            continue;
        }
        let argument = command_args::single_argument(c.params);
        let unavailable = if argument.is_some() { reason(app, c.id) } else { Some(tl!("Needs arguments").to_string()) };
        let (label, english) = (crate::i18n::t(c.label).to_string(), c.label.into());
        items.push(Item { id: c.id.into(), label, english, path: String::new(), keys: None, unavailable, argument });
    }
    for it in &mut items {
        it.keys = keys(app, &it.id);
    }
    items
}

/// The rows for the open search's query, best first (what the list shows, before it is cut to
/// [`MAX_ROWS`]).
pub fn results(app: &FilmcraftApp) -> Vec<Item> {
    let query = app.ui.command_search.as_ref().map(|o| o.query.as_str()).unwrap_or_default();
    let items = catalog(app);
    ranked(&items, query, &app.session.prefs.general.recent_commands).into_iter().map(|i| items[i].clone()).collect()
}

/// The one typed value an engine command asks for, if that is all it needs.
fn engine_argument(id: &str) -> Option<Arg> {
    filmcraft_engine::find_command(id).and_then(|c| command_args::single_argument(c.params))
}

/// The engine's reason a command cannot run now, translated.
fn reason(app: &FilmcraftApp, id: &str) -> Option<String> {
    let c = filmcraft_engine::find_command(id)?;
    (c.enabled)(&app.session).err().map(|why| crate::i18n::t(&why).to_string())
}

/// The English name of a command the menus list under a translated one.
fn english(id: &str) -> Option<&'static str> {
    if let Some(c) = filmcraft_engine::find_command(id) {
        return Some(c.label);
    }
    if let Some(c) = crate::menus::UI_COMMANDS.iter().chain(crate::panels::keyboard::COMMANDS).find(|c| c.id == id) {
        return Some(c.label);
    }
    PanelKind::ALL.into_iter().find(|p| crate::menus::panel_command_id(*p) == id).map(PanelKind::title)
}

/// The current key of a command: its application-wide one, else the first panel one with the
/// panel's name.
fn keys(app: &FilmcraftApp, id: &str) -> Option<String> {
    let shortcuts = &app.session.shortcuts;
    if let Some(k) = shortcuts.primary(id) {
        return Some(crate::menus::shortcut_text(&k));
    }
    let b = shortcuts.for_command(id).into_iter().find(|b| b.panel.is_some())?;
    Some(format!("{} ({})", crate::menus::shortcut_text(&b.keys), crate::i18n::t(b.panel.as_deref().unwrap_or_default())))
}

// ---------------------------------------------------------------- state

/// Open the search, remembering where the focus was. Again while it is open: back to its field.
pub fn open(app: &mut FilmcraftApp, ctx: &egui::Context) {
    if let Some(open) = app.ui.command_search.as_mut() {
        open.focus_field = true;
        return;
    }
    let egui_focus = ctx.memory(|m| m.focused()).filter(|id| *id != field_id());
    app.ui.command_search = Some(Open { panel: Some(app.ui.focused), egui_focus, focus_field: true, ..Open::default() });
    ctx.request_repaint();
}

pub(crate) fn dismiss(app: &mut FilmcraftApp, ctx: &egui::Context) {
    if let Some(open) = app.ui.command_search.take() {
        give_focus_back(app, ctx, &open);
    }
}

/// Remember `id` as the newest recent command (in the user's preferences).
pub fn note_recent(app: &mut FilmcraftApp, id: &str) {
    if id == COMMAND || app.session.prefs.general.recent_commands.first().is_some_and(|c| c == id) {
        return;
    }
    let mut next = app.session.prefs.clone();
    if next.note_recent_command(id)
        && let Err(e) = app.session.set_prefs(next)
    {
        log::warn!("could not save the recent commands: {e}");
    }
}

/// While the search is open, take the keys that choose, run and close from this pass's input,
/// before the shortcuts and panels see them. True = the search is open (no shortcut runs).
pub(crate) fn take_keys(app: &mut FilmcraftApp, ctx: &egui::Context) -> bool {
    let Some(open) = app.ui.command_search.as_mut() else { return false };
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
        push(i.count_and_consume_key(Modifiers::COMMAND, Key::Enter).min(1), Action::Run { keep_open: true });
        push(i.count_and_consume_key(Modifiers::NONE, Key::Enter).min(1), Action::Run { keep_open: false });
        push(i.count_and_consume_key(Modifiers::NONE, Key::Escape).min(1), Action::Close);
    });
    true
}

fn field_id() -> egui::Id {
    egui::Id::unique("command-search-field")
}

fn row_id(i: usize) -> egui::Id {
    egui::Id::unique(("command-search-row", i))
}

enum Outcome {
    Run { item: usize, keep_open: bool },
    Close,
}

// ---------------------------------------------------------------- drawing

/// Draw the open search and act on its keys and clicks.
pub fn show(app: &mut FilmcraftApp, ctx: &egui::Context) {
    let Some(mut open) = app.ui.command_search.take() else { return };
    if open.stage.is_some() {
        return show_stage(app, ctx, open);
    }
    let items = catalog(app);
    let mut order = ranked(&items, &open.query, &app.session.prefs.general.recent_commands);
    order.truncate(MAX_ROWS);
    let mut outcome = None;
    for a in std::mem::take(&mut open.pending) {
        let last = order.len().saturating_sub(1);
        match a {
            Action::Up => open.selected = open.selected.saturating_sub(1),
            Action::Down => open.selected = (open.selected + 1).min(last),
            Action::Run { keep_open } => outcome = order.get(open.selected).map(|&item| Outcome::Run { item, keep_open }),
            Action::Close => outcome = Some(Outcome::Close),
        }
        open.reveal = matches!(a, Action::Up | Action::Down);
    }
    open.selected = open.selected.min(order.len().saturating_sub(1));
    let query = open.query.clone();
    let (clicked, outside) = draw(app, ctx, &mut open, &items, &order);
    if open.query != query {
        open.selected = 0;
    }
    if let Some(item) = clicked {
        outcome = Some(Outcome::Run { item, keep_open: false });
    } else if outside {
        outcome = Some(Outcome::Close);
    }
    finish(app, ctx, open, &items, outcome);
}

fn finish(app: &mut FilmcraftApp, ctx: &egui::Context, mut open: Open, items: &[Item], outcome: Option<Outcome>) {
    match outcome {
        None => app.ui.command_search = Some(open),
        Some(Outcome::Close) => give_focus_back(app, ctx, &open),
        // not presented as run: the row says why, and the search stays as it is
        Some(Outcome::Run { item, .. }) if items[item].unavailable.is_some() => app.ui.command_search = Some(open),
        // a command that needs a value asks for it first
        Some(Outcome::Run { item, .. }) if let Some(arg) = items[item].argument.clone() => {
            open.stage = Some(Stage { item: items[item].clone(), arg, text: String::new(), error: None });
            open.focus_field = true;
            app.ui.command_search = Some(open);
            ctx.request_repaint();
        }
        Some(Outcome::Run { item, .. }) if items[item].id == crate::menus::MANUAL_COMMAND => {
            give_focus_back(app, ctx, &open);
            if let Err(e) = crate::menus::invoke(app, ctx, &items[item].id, json!({})) {
                app.ui.status = e;
            }
        }
        Some(Outcome::Run { item, keep_open }) => {
            // the field gives up the keyboard first, so Copy, Paste… act on the editor, not on it
            ctx.memory_mut(|m| m.surrender_focus(field_id()));
            if let Some(panel) = open.panel {
                app.ui.focused = panel;
            }
            if let Err(e) = crate::menus::invoke(app, ctx, &items[item].id, json!({})) {
                app.ui.status = e;
            }
            if keep_open {
                open.focus_field = true;
                app.ui.command_search = Some(open);
            } else {
                give_focus_back(app, ctx, &open);
            }
            ctx.request_repaint();
        }
    }
}

/// The panel and the widget that had focus before the search get it back, unless the command
/// opened a dialog of its own.
fn give_focus_back(app: &mut FilmcraftApp, ctx: &egui::Context, open: &Open) {
    if let Some(panel) = open.panel {
        app.ui.focused = panel;
    }
    ctx.memory_mut(|m| {
        m.surrender_focus(field_id());
        m.surrender_focus(command_args::field_id());
    });
    if app.dialog.is_none()
        && app.ui.clip_dialog.is_none()
        && let Some(id) = open.egui_focus
    {
        ctx.memory_mut(|m| m.request_focus(id));
    }
}

/// The search window: the field, then the list. Returns the row clicked and whether a click
/// landed outside the window.
fn draw(app: &mut FilmcraftApp, ctx: &egui::Context, open: &mut Open, items: &[Item], order: &[usize]) -> (Option<usize>, bool) {
    let mut clicked = None;
    let outside = window(app, ctx, |app, ui, width| {
        field(app, ui, open, width);
        clicked = list(app, ui, open, items, order, width);
    });
    (clicked, outside)
}

/// The search's window around `content`; true when a click landed outside it.
fn window(app: &mut FilmcraftApp, ctx: &egui::Context, content: impl FnOnce(&mut FilmcraftApp, &mut egui::Ui, f32)) -> bool {
    let t = app.tokens;
    let screen = ctx.content_rect();
    let width = WIDTH.min(screen.width() - 32.0).max(200.0);
    let area = egui::Area::new(egui::Id::unique("command-search"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos2(screen.center().x - width / 2.0, screen.top() + TOP))
        .show(ctx, |ui| {
            let frame = egui::Frame::new()
                .fill(t.panel_bg)
                .stroke(Stroke::new(1.0, t.field_border))
                .corner_radius(10)
                .inner_margin(8)
                .shadow(ctx.global_style().visuals.popup_shadow);
            let builder = UiBuilder::new().accessibility_role(Role::Dialog).accessibility_label(tl!("Find Command"));
            ui.scope_builder(builder, |ui| {
                frame.show(ui, |ui| {
                    ui.set_width(width);
                    content(app, ui, width);
                });
            });
        });
    ctx.input(|i| i.pointer.any_pressed()) && ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| !area.response.rect.contains(p))
}

// ---------------------------------------------------------------- argument stage

/// The open search asking for the chosen command's value: Return runs it with the value, Escape
/// goes back to the list, a click outside closes the search.
fn show_stage(app: &mut FilmcraftApp, ctx: &egui::Context, mut open: Open) {
    let Some(mut stage) = open.stage.take() else { return };
    let (mut submit, mut back) = (None, false);
    for a in std::mem::take(&mut open.pending) {
        match a {
            Action::Run { keep_open } => submit = Some(keep_open),
            Action::Close => back = true,
            Action::Up | Action::Down => {}
        }
    }
    let focus = std::mem::take(&mut open.focus_field);
    let outside = window(app, ctx, |app, ui, width| {
        let shown = command_args::Shown { command: &stage.item.label, arg: &stage.arg, error: stage.error.as_deref(), focus, width };
        command_args::stage_ui(app, ui, &shown, &mut stage.text);
    });
    if outside {
        return give_focus_back(app, ctx, &open);
    }
    if back {
        ctx.memory_mut(|m| m.surrender_focus(command_args::field_id()));
        open.focus_field = true;
        app.ui.command_search = Some(open);
        ctx.request_repaint();
        return;
    }
    let Some(keep_open) = submit else {
        open.stage = Some(stage);
        app.ui.command_search = Some(open);
        return;
    };
    match run_stage(app, ctx, &open, &stage) {
        Ok(()) if keep_open => {
            open.focus_field = true;
            app.ui.command_search = Some(open);
        }
        Ok(()) => give_focus_back(app, ctx, &open),
        // not presented as run: the stage says why and keeps the value to correct
        Err(why) => {
            stage.error = Some(why);
            open.stage = Some(stage);
            app.ui.command_search = Some(open);
        }
    }
    ctx.request_repaint();
}

/// Run the stage's command with its typed value, in the panel that had focus before the search.
fn run_stage(app: &mut FilmcraftApp, ctx: &egui::Context, open: &Open, stage: &Stage) -> Result<(), String> {
    let params = stage.arg.params(&stage.text)?;
    if let Some(panel) = open.panel {
        app.ui.focused = panel;
    }
    crate::menus::invoke(app, ctx, &stage.item.id, params).map_err(|e| stage.arg.rejected(e))?;
    note_recent(app, &stage.item.id);
    Ok(())
}

fn field(app: &mut FilmcraftApp, ui: &mut egui::Ui, open: &mut Open, width: f32) {
    let t = app.tokens;
    let (rect, _) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
    ui.painter().rect_filled(rect, 8.0, t.field_bg);
    crate::icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(rect.min.x + 18.0, rect.center().y), vec2(14.0, 14.0)),
        crate::icons::Icon::Search,
        t.text_faint,
    );
    let inner = Rect::from_min_max(pos2(rect.min.x + 34.0, rect.min.y + 8.0), pos2(rect.max.x - 10.0, rect.max.y - 8.0));
    let edit = egui::TextEdit::singleline(&mut open.query)
        .id(field_id())
        .hint_text(tl!("Command name"))
        .frame(egui::Frame::NONE)
        .font(Tokens::ui(15.0))
        .desired_width(inner.width())
        .align(Align2::LEFT_CENTER);
    let resp = crate::widgets::accessible_name(ui.put(inner, edit), tl!("Command name"));
    if std::mem::take(&mut open.focus_field) || !ui.ctx().memory(|m| m.focused().is_some()) {
        resp.request_focus();
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(rect, 8.0, Stroke::new(2.0, t.focus), StrokeKind::Inside);
    }
    app.auto.add("commandSearch.field", rect, tl!("Command name"));
}

fn list(app: &mut FilmcraftApp, ui: &mut egui::Ui, open: &mut Open, items: &[Item], order: &[usize], width: f32) -> Option<usize> {
    let t = app.tokens;
    if order.is_empty() {
        if !open.query.trim().is_empty() {
            ui.add_space(10.0);
            ui.label(egui::RichText::new(tl!("No matching commands")).font(Tokens::ui(13.0)).color(t.text_dim));
            ui.add_space(4.0);
        }
        return None;
    }
    ui.add_space(6.0);
    let mut clicked = None;
    let names = duplicate_names(items, order);
    let builder = UiBuilder::new().accessibility_role(Role::ListBox).accessibility_label(tl!("Commands"));
    ui.scope_builder(builder, |ui| {
        egui::ScrollArea::vertical().max_height(LIST_H).auto_shrink([false, true]).show(ui, |ui| {
            for (row, &i) in order.iter().enumerate() {
                let selected = row == open.selected;
                if let Some(r) = row_ui(app, ui, &items[i], row, selected, names.contains(&items[i].label), width) {
                    if selected && std::mem::take(&mut open.reveal) {
                        r.scroll_to_me(None);
                    }
                    if r.hovered() && ui.input(|inp| inp.pointer.delta() != egui::Vec2::ZERO) {
                        open.selected = row;
                    }
                    if r.clicked() {
                        clicked = Some(i);
                    }
                }
            }
        });
    });
    // the field keeps the keyboard; assistive technology follows the selected row
    let selected = row_id(open.selected).accesskit_id();
    ui.ctx().accesskit_node_builder(field_id(), |node| node.set_active_descendant(selected));
    clicked
}

/// Names that more than one listed command has: those rows add their menu path.
fn duplicate_names(items: &[Item], order: &[usize]) -> Vec<String> {
    let mut seen: Vec<&str> = Vec::new();
    let mut twice = Vec::new();
    for &i in order {
        let l = items[i].label.as_str();
        if seen.contains(&l) {
            twice.push(l.to_string());
        } else {
            seen.push(l);
        }
    }
    twice
}

fn row_ui(app: &mut FilmcraftApp, ui: &mut egui::Ui, item: &Item, row: usize, selected: bool, with_path: bool, width: f32) -> Option<egui::Response> {
    let t = app.tokens;
    let h = if item.unavailable.is_some() { ROW_WITH_REASON_H } else { ROW_H };
    let (rect, _) = ui.allocate_exact_size(vec2(width - 12.0, h), Sense::hover());
    let resp = ui.interact(rect, row_id(row), Sense::click());
    let enabled = item.unavailable.is_none();
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, enabled, selected, &item.label));
    let description = [item.keys.clone(), item.unavailable.clone()].into_iter().flatten().collect::<Vec<_>>().join(", ");
    ui.ctx().accesskit_node_builder(resp.id, |node| {
        node.set_selected(selected);
        if !enabled {
            node.set_disabled();
        }
        if !description.is_empty() {
            node.set_description(description);
        }
    });
    if !ui.is_rect_visible(rect) {
        return Some(resp);
    }
    let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    if selected {
        p.rect_filled(rect, 6.0, t.row_selected);
        // a shape as well as a fill: the selection stays visible beside the focused field
        p.rect_stroke(rect, 6.0, Stroke::new(2.0, t.focus), StrokeKind::Inside);
    } else if resp.hovered() {
        p.rect_filled(rect, 6.0, t.hover);
    }
    let name_y = if enabled { rect.center().y } else { rect.min.y + 14.0 };
    let name_color = if enabled { t.text } else { t.text_dim };
    let name = p.text(pos2(rect.min.x + 10.0, name_y), Align2::LEFT_CENTER, &item.label, Tokens::ui(13.0), name_color);
    if with_path && !item.path.is_empty() {
        p.text(pos2(name.max.x + 10.0, name_y), Align2::LEFT_CENTER, &item.path, Tokens::ui(12.0), t.text_faint);
    }
    if let Some(keys) = &item.keys {
        p.text(pos2(rect.max.x - 10.0, name_y), Align2::RIGHT_CENTER, keys, Tokens::mono(12.0), t.text_dim);
    }
    if let Some(why) = &item.unavailable {
        p.text(pos2(rect.min.x + 10.0, rect.max.y - 12.0), Align2::LEFT_CENTER, why, Tokens::ui(11.5), t.text_faint);
    }
    app.auto.add(&format!("commandSearch.row.{row}"), rect, &item.label);
    Some(resp)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, label: &str) -> Item {
        Item { id: id.into(), label: label.into(), english: label.into(), path: String::new(), keys: None, unavailable: None, argument: None }
    }

    fn ids(items: &[Item], order: &[usize]) -> Vec<String> {
        order.iter().map(|&i| items[i].id.clone()).collect()
    }

    /// Editors find a command by the word they say, even when the menu calls it something else.
    #[test]
    fn everyday_words_find_their_command() {
        let items = vec![item("sequence.addEdit", "Add Edit"), item("edit.rippleDelete", "Ripple Delete"), item("clip.speedDuration", "Speed/Duration…")];
        for (word, id) in [("カット", "sequence.addEdit"), ("split", "sequence.addEdit"), ("詰めて", "edit.rippleDelete"), ("スロー", "clip.speedDuration")]
        {
            assert_eq!(ids(&items, &ranked(&items, word, &[])).first().map(String::as_str), Some(id), "{word}");
        }
    }

    #[test]
    fn a_word_start_match_comes_before_a_run_inside_a_word_and_both_before_scattered_letters() {
        let items = [item("a", "Extend Selection"), item("b", "Speed"), item("c", "Edit Points"), item("d", "Play")];
        assert_eq!(ids(&items, &ranked(&items, "ed", &[])), ["c", "b", "a"]);
    }

    #[test]
    fn matching_ignores_case_and_reads_the_english_name_the_menu_path_and_the_id() {
        let mut razor = item("tool.razor", "カミソリツール");
        razor.english = "Razor Tool".into();
        let mut general = item("app.settings.general", "一般…");
        general.path = "編集 ▸ 環境設定".into();
        let items = [razor, general];
        assert_eq!(ids(&items, &ranked(&items, "RAZOR", &[])), ["tool.razor"]);
        assert_eq!(ids(&items, &ranked(&items, "環境設定", &[])), ["app.settings.general"]);
        assert_eq!(ids(&items, &ranked(&items, "settings.gen", &[])), ["app.settings.general"]);
        assert_eq!(ids(&items, &ranked(&items, "かみそり", &[])), ["tool.razor"], "hiragana finds a katakana name");
    }

    #[test]
    fn a_command_that_cannot_run_comes_after_the_ones_that_can_with_as_good_a_match() {
        let mut redo = item("edit.redo", "Redo");
        redo.unavailable = Some("nothing to redo".into());
        let items = [redo, item("x", "Render Audio"), item("y", "Track Select Forward Tool")];
        assert_eq!(ids(&items, &ranked(&items, "re", &[])), ["x", "edit.redo", "y"]);
        assert_eq!(ids(&items, &ranked(&items, "redo", &[])), ["edit.redo", "x", "y"], "its whole name beats scattered letters");
    }

    #[test]
    fn equal_matches_are_ordered_by_how_recently_they_ran() {
        let items = [item("a", "Mark In"), item("b", "Mark Out"), item("c", "Mark Clip")];
        let recent = ["c".to_string(), "b".to_string()];
        assert_eq!(ids(&items, &ranked(&items, "mark", &recent)), ["c", "b", "a"]);
    }

    #[test]
    fn an_empty_query_lists_the_recent_commands_newest_first_and_at_most_eight() {
        let items: Vec<Item> = (0..12).map(|i| item(&format!("c{i}"), &format!("Command {i}"))).collect();
        let recent: Vec<String> = (0..12).rev().map(|i| format!("c{i}")).chain(["gone".to_string()]).collect();
        let shown = ids(&items, &ranked(&items, "  ", &recent));
        assert_eq!(shown, ["c11", "c10", "c9", "c8", "c7", "c6", "c5", "c4"]);
    }

    #[test]
    fn letters_out_of_order_do_not_match() {
        let items = [item("a", "Razor Tool")];
        assert!(ranked(&items, "tr", &[]).is_empty(), "no r after the t");
    }
}
