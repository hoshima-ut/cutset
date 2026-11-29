//! File ▸ Open Recovery Version as Copy… (#36): the open project's auto-saves as rows of facts the
//! engine read from each file (`file.recoveryVersions`), and Open as Copy, which opens the chosen
//! one as a separately named project (`file.openRecoveryAs`). Unsaved changes are asked about
//! first, as for Open Project. Home opens the same list for a project it cannot open
//! ([`open_for`]); the copy then opens in Edit, as a project opened from Home does.
//!
//! Automation ids: `recoveryVersions.row.<n>`, `recoveryVersions.openCopy`, `recoveryVersions.cancel`.

use egui::{Align2, Frame, Margin, RichText, Sense, Stroke, StrokeKind, UiBuilder, pos2, vec2};
use serde_json::{Value, json};

use crate::theme::Tokens;
use crate::{Dialog, FilmcraftApp};

const WIDTH: f32 = 600.0;
const ROW_H: f32 = 34.0;
const MAX_LIST_H: f32 = 320.0;
/// Where each column starts, from the row's left edge: saved, sequences, last sequence, clips.
const COLUMNS: [f32; 4] = [12.0, 140.0, 240.0, 460.0];

/// The versions listed when the dialog opened and the chosen row.
#[derive(Default)]
pub struct VersionList {
    pub rows: Vec<Value>,
    pub choice: usize,
    /// The project the versions belong to, when it is not the open one (Home).
    pub project: Option<String>,
    /// The chosen row takes the keyboard focus on the next frame.
    focus: bool,
}

/// Whether a listed version can be opened.
pub fn readable(row: &Value) -> bool {
    row["error"].is_null()
}

/// Read the versions and show the dialog (the menu entry without parameters).
pub fn open(app: &mut FilmcraftApp) -> Result<Value, String> {
    open_for(app, None)
}

/// The versions of `project` (the open project when None).
fn versions(app: &mut FilmcraftApp, project: Option<&str>) -> Result<Vec<Value>, String> {
    let params = project.map_or_else(|| json!({}), |p| json!({ "project": p }));
    let r = app.session.execute("file.recoveryVersions", params).map_err(|e| e.to_string())?;
    Ok(r["versions"].as_array().cloned().unwrap_or_default())
}

/// Read the versions of `project` (the open project when None) and show the dialog.
pub fn open_for(app: &mut FilmcraftApp, project: Option<&str>) -> Result<Value, String> {
    let rows = versions(app, project)?;
    let choice = rows.iter().position(readable).unwrap_or(0);
    let n = rows.len();
    let project = project.map(str::to_string);
    app.file_dialogs.versions = VersionList { rows, choice, project, focus: true };
    app.dialog = Some(Dialog::RecoveryVersions);
    Ok(json!({"dialog": "recoveryVersions", "versions": n}))
}

/// Open `version` as a copy; with unsaved changes the copy is written first and the Save Project
/// prompt decides whether it opens. From Home, the copy opens in Edit.
fn open_copy(app: &mut FilmcraftApp, version: &str) -> bool {
    let from_home = app.ui.mode == crate::state::Mode::Import;
    if !app.session.is_dirty() {
        return match app.session.execute("file.openRecoveryAs", json!({ "version": version })) {
            Ok(_) => {
                if from_home {
                    app.ui.mode = crate::state::Mode::Edit;
                }
                true
            }
            Err(e) => {
                app.ui.status = e.to_string();
                false
            }
        };
    }
    match app.session.execute("file.openRecoveryAs", json!({ "version": version, "open": false })) {
        Ok(r) => {
            let path = r["path"].as_str().unwrap_or_default().to_string();
            if crate::panels::clip_dialogs::ask_before_open(app, &path).is_none() {
                match app.session.execute("file.open", json!({ "path": path })) {
                    Ok(_) if from_home => app.ui.mode = crate::state::Mode::Edit,
                    Ok(_) => {}
                    Err(e) => app.ui.status = e.to_string(),
                }
            } else if from_home && let Some(info) = app.ui.clip_dialog.as_mut().and_then(|d| d.info.as_object_mut()) {
                info.insert("editAfterOpen".into(), json!(true));
            }
            true
        }
        Err(e) => {
            app.ui.status = e.to_string();
            false
        }
    }
}

fn count(v: &Value) -> String {
    v.as_u64().map(|n| n.to_string()).unwrap_or_default()
}

/// What a row shows, column by column (an unreadable version says so in place of its facts).
fn cells(row: &Value) -> Vec<String> {
    let saved = row["savedShort"].as_str().unwrap_or("—").to_string();
    if !readable(row) {
        return vec![saved, tl!("Unreadable").to_string()];
    }
    vec![saved, count(&row["sequences"]), row["lastSequence"].as_str().unwrap_or("—").to_string(), count(&row["clips"])]
}

fn header(app: &FilmcraftApp, ui: &mut egui::Ui) {
    let t = app.tokens;
    let (rect, _) = ui.allocate_exact_size(vec2(WIDTH - 56.0, 20.0), Sense::hover());
    let names = [tl!("Saved At"), tl!("Sequence Count"), tl!("Last Sequence"), tl!("Clip Count")];
    for (x, name) in COLUMNS.iter().zip(names) {
        ui.painter().text(pos2(rect.min.x + x, rect.center().y), Align2::LEFT_CENTER, name, Tokens::ui(11.5), t.text_dim);
    }
}

/// One row; returns its response.
fn row_ui(app: &mut FilmcraftApp, ui: &mut egui::Ui, i: usize, row: &Value, selected: bool) -> egui::Response {
    let t = app.tokens;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, 8.0, t.row_selected);
        ui.painter().rect_stroke(rect, 8.0, Stroke::new(2.0, t.playhead), StrokeKind::Inside);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 8.0, t.hover);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), 10.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    let shown = cells(row);
    let painter = ui.painter().with_clip_rect(rect.shrink(2.0));
    for (k, (x, text)) in COLUMNS.iter().zip(&shown).enumerate() {
        let colour = if k == 1 && !readable(row) { t.danger } else { t.text };
        let font = if k == 0 { Tokens::mono(13.0) } else { Tokens::ui(13.0) };
        painter.text(pos2(rect.min.x + x, rect.center().y), Align2::LEFT_CENTER, text, font, colour);
    }
    let name = shown.join(", ");
    app.auto.add(&format!("recoveryVersions.row.{i}"), rect, &name);
    let path = row["path"].as_str().unwrap_or_default().to_string();
    let resp = resp.on_hover_text(path);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, selected, &name));
    ui.ctx().accesskit_node_builder(resp.id, |node| node.set_selected(selected));
    resp
}

/// The rows in a list box; returns a row that was double-clicked.
fn rows_ui(app: &mut FilmcraftApp, ui: &mut egui::Ui, list: &mut VersionList) -> Option<usize> {
    let mut chosen = None;
    let builder = UiBuilder::new().accessibility_role(egui::Role::ListBox).accessibility_label(tl!("Recovery Versions"));
    ui.scope_builder(builder, |ui| {
        egui::ScrollArea::vertical().id_salt("recovery-versions-scroll").max_height(MAX_LIST_H).auto_shrink([false, true]).show(ui, |ui| {
            for (i, row) in list.rows.iter().enumerate() {
                let resp = row_ui(app, ui, i, row, i == list.choice);
                if resp.clicked() {
                    list.choice = i;
                }
                if resp.double_clicked() {
                    chosen = Some(i);
                }
                if i == list.choice && list.focus {
                    resp.request_focus();
                    resp.scroll_to_me(None);
                }
            }
        });
    });
    list.focus = false;
    chosen
}

/// ↑↓ move the chosen row (and the focus with it).
fn keys(ctx: &egui::Context, list: &mut VersionList) {
    let (up, down) = ctx.input(|i| (i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown)));
    let last = list.rows.len().saturating_sub(1);
    let next = if up {
        list.choice.saturating_sub(1)
    } else if down {
        (list.choice + 1).min(last)
    } else {
        return;
    };
    list.choice = next;
    list.focus = true;
}

/// Draw the dialog; returns whether it stays open.
pub fn show(app: &mut FilmcraftApp, ctx: &egui::Context) -> bool {
    let t = app.tokens;
    let mut list = std::mem::take(&mut app.file_dialogs.versions);
    let mut open = true;
    let mut go = None;
    keys(ctx, &mut list);
    let r = egui::Modal::new(egui::Id::unique("recovery-versions-modal")).frame(super::file_dialogs::modal_frame(&t)).show(ctx, |ui| {
        ui.set_width(WIDTH);
        Frame::new().inner_margin(Margin { left: 28, right: 28, top: 24, bottom: 20 }).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tl!("Recovery Versions")).size(18.0).strong().color(t.text));
                if let Some(project) = &list.project {
                    ui.label(RichText::new(crate::panels::import_mode::display_name(project)).size(14.0).color(t.text_dim));
                }
            });
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            if list.rows.is_empty() {
                ui.label(RichText::new(tl!("No recovery versions")).size(13.5).color(t.text_dim));
            } else {
                header(app, ui);
                go = rows_ui(app, ui, &mut list);
            }
            ui.add_space(16.0);
            let can_open = list.rows.get(list.choice).is_some_and(readable);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_enabled_ui(can_open, |ui| {
                    if super::file_dialogs::button(app, ui, "recoveryVersions.openCopy", tl!("Open as Copy"), true) {
                        go = Some(list.choice);
                    }
                });
                if super::file_dialogs::button(app, ui, "recoveryVersions.cancel", tl!("Cancel"), false) {
                    open = false;
                }
            });
            if can_open && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                go = Some(list.choice);
            }
        });
    });
    if let Some(version) = go.and_then(|i| list.rows.get(i)).filter(|r| readable(r)).and_then(|r| r["path"].as_str()).map(str::to_string)
        && open_copy(app, &version)
    {
        open = false;
    }
    if (r.should_close() || crate::framework::escape_pressed(ctx)) && !ctx.input(|i| i.pointer.any_down()) {
        open = false;
    }
    app.file_dialogs.versions = list;
    open
}
