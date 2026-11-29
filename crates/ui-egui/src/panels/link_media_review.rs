//! Link Media, the parts for checking before linking (issue #28): the found files that are not
//! exact matches, which wait until the editor accepts them (`media.relinkAll`), and the grouping of
//! the missing list by volume.
//!
//! Automation ids: `linkMedia.confirm.<n>`, `linkMedia.confirm.<n>.accept`,
//! `linkMedia.confirm.<n>.skip`, `linkMedia.confirmAll`, `linkMedia.volume.<n>`.

use egui::accesskit::Role;
use egui::{RichText, UiBuilder};
use filmcraft_engine::relink::Confirmation;
use serde_json::json;

use crate::FilmcraftApp;
use crate::state::LinkMediaDraft;

/// What the editor chose in the confirmation list this frame.
pub(crate) enum Review {
    Accept(Confirmation),
    Skip(Confirmation),
    AcceptAll,
}

/// The volume a path lives on: the mount (`/Volumes/NAS-02`, `/media/<user>/<name>`,
/// `/mnt/<name>`), the drive (`D:`) or the share (`//server/share`); else the startup disk (`/`).
pub(crate) fn volume_of(path: &str) -> String {
    let p = path.replace('\\', "/");
    let parts: Vec<&str> = p.split('/').collect();
    let take = |n: usize| if parts.len() > n { parts[..n].join("/") } else { "/".to_string() };
    match parts.as_slice() {
        ["", "", server, share, ..] if !server.is_empty() && !share.is_empty() => format!("//{server}/{share}"),
        [drive, ..] if drive.len() == 2 && drive.ends_with(':') => drive.to_ascii_uppercase(),
        ["", "Volumes", name, _, ..] if !name.is_empty() => take(3),
        ["", "media", user, name, _, ..] if !user.is_empty() && !name.is_empty() => take(4),
        ["", "mnt", name, _, ..] if !name.is_empty() => take(3),
        _ => "/".to_string(),
    }
}

/// Order `rows` by volume (keeping their order within one) when they span more than one, and
/// say before which row each volume's heading goes, with that volume's row count.
pub(crate) fn by_volume<T: Clone>(rows: &[T], path: impl Fn(&T) -> &str) -> (Vec<T>, Vec<Option<(String, usize)>>) {
    let vols: Vec<String> = rows.iter().map(|r| volume_of(path(r))).collect();
    let mut order: Vec<String> = Vec::new();
    for v in &vols {
        if !order.contains(v) {
            order.push(v.clone());
        }
    }
    if order.len() < 2 {
        return (rows.to_vec(), vec![None; rows.len()]);
    }
    let mut sorted = Vec::with_capacity(rows.len());
    let mut heads = Vec::with_capacity(rows.len());
    for v in &order {
        let members: Vec<&T> = rows.iter().zip(&vols).filter(|(_, rv)| *rv == v).map(|(r, _)| r).collect();
        for (k, r) in members.iter().enumerate() {
            heads.push((k == 0).then(|| (v.clone(), members.len())));
            sorted.push((*r).clone());
        }
    }
    (sorted, heads)
}

/// The heading row of volume number `g` in the missing list's grid: its name and row count.
pub(crate) fn volume_heading(ui: &mut egui::Ui, g: usize, head: &(String, usize), t: &crate::theme::Tokens, elems: &mut super::media_dialogs::Elems) {
    let (volume, n) = head;
    let r = ui.label(RichText::new(volume).strong().color(t.text));
    elems.push((format!("linkMedia.volume.{g}"), r.rect, volume.clone()));
    ui.label(RichText::new(n.to_string()).color(t.text_dim));
    ui.end_row();
}

/// A `differs` name from the engine as a short translated label.
fn differs_label(name: &str) -> &'static str {
    match name {
        "fileName" => tl!("File Name"),
        "extension" => tl!("File Extension"),
        "clipId" => tl!("Clip ID"),
        "duration" => tl!("Duration"),
        "startTimecode" => tl!("Media Start"),
        "frameSize" => tl!("Frame Size"),
        "frameRate" => tl!("Frame Rate"),
        "videoStream" => tl!("Video"),
        "audioChannels" => tl!("Audio Channels"),
        "reelName" => tl!("Reel Name"),
        _ => tl!("Other"),
    }
}

/// The candidates to list: those for clips still in the dialog that the editor has not skipped.
pub(crate) fn pending(app: &FilmcraftApp, d: &LinkMediaDraft, items: &[u64]) -> Vec<Confirmation> {
    let skipped = |c: &Confirmation| d.skipped_confirm.iter().any(|(i, p)| *i == c.item && *p == c.path);
    app.session.offline.confirm.iter().filter(|c| items.contains(&c.item) && !skipped(c)).cloned().collect()
}

/// Draw the confirmation list (nothing when `rows` is empty); returns the editor's choice.
pub(crate) fn show(app: &FilmcraftApp, ui: &mut egui::Ui, rows: &[Confirmation], elems: &mut super::media_dialogs::Elems) -> Option<Review> {
    if rows.is_empty() {
        return None;
    }
    let t = app.tokens;
    let mut choice = None;
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(RichText::new(tl!("Needs Confirmation")).strong().color(t.text));
        ui.label(RichText::new(rows.len().to_string()).color(t.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let r = ui.button(tl!("Accept All"));
            elems.push(("linkMedia.confirmAll".into(), r.rect, "Accept All".into()));
            if r.clicked() {
                choice = Some(Review::AcceptAll);
            }
        });
    });
    let list = UiBuilder::new().accessibility_role(Role::List).accessibility_label(tl!("Needs Confirmation"));
    ui.scope_builder(list, |ui| {
        egui::ScrollArea::vertical().id_salt("link-media-confirm-scroll").max_height(150.0).auto_shrink([false, true]).show(ui, |ui| {
            for (k, c) in rows.iter().enumerate() {
                if let Some(r) = row(app, ui, k, c, elems) {
                    choice = Some(r);
                }
            }
        });
    });
    choice
}

fn row(app: &FilmcraftApp, ui: &mut egui::Ui, k: usize, c: &Confirmation, elems: &mut super::media_dialogs::Elems) -> Option<Review> {
    let t = app.tokens;
    let clip = app.session.project.item(filmcraft_engine::project::ItemId(c.item)).map(|i| i.name.clone()).unwrap_or_default();
    let differs: Vec<&str> = c.differs.iter().map(|n| differs_label(n)).collect();
    let name = format!("{clip}, {}, {}", c.path, differs.join(", "));
    let mut choice = None;
    let item = UiBuilder::new().accessibility_role(Role::ListItem).accessibility_label(name.clone());
    let r = ui.scope_builder(item, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(&clip).strong().color(t.text));
            for label in &differs {
                egui::Frame::new().stroke(egui::Stroke::new(1.0, t.field_border)).corner_radius(t.radius_sm).inner_margin(egui::Margin::symmetric(5, 1)).show(
                    ui,
                    |ui| {
                        ui.label(RichText::new(*label).small().color(t.text));
                    },
                );
            }
            // the buttons sit at the right edge, in reading (and Tab) order
            let font = egui::TextStyle::Button.resolve(ui.style());
            let pad = 2.0 * ui.spacing().button_padding.x + ui.spacing().item_spacing.x;
            let width: f32 =
                [tl!("Accept"), tl!("Skip")].iter().map(|s| ui.painter().layout_no_wrap((*s).to_string(), font.clone(), t.text).size().x + pad).sum();
            ui.add_space((ui.available_width() - width).max(0.0));
            let accept = named(ui.button(RichText::new(tl!("Accept")).strong()), format!("{} {clip}", tl!("Accept")));
            elems.push((format!("linkMedia.confirm.{k}.accept"), accept.rect, format!("Accept {clip}")));
            let skip = named(ui.button(tl!("Skip")), format!("{} {clip}", tl!("Skip")));
            elems.push((format!("linkMedia.confirm.{k}.skip"), skip.rect, format!("Skip {clip}")));
            if accept.clicked() {
                choice = Some(Review::Accept(c.clone()));
            } else if skip.clicked() {
                choice = Some(Review::Skip(c.clone()));
            }
        });
        let hover = [c.path.clone(), c.problems.join("\n")].join("\n");
        ui.add(egui::Label::new(RichText::new(&c.path).small().color(t.text_dim)).truncate()).on_hover_text(hover);
        ui.add_space(4.0);
    });
    elems.push((format!("linkMedia.confirm.{k}"), r.response.rect, name));
    choice
}

/// The visible label, then the clip it acts on, so each row's buttons can be told apart.
fn named(r: egui::Response, name: String) -> egui::Response {
    if r.ctx.has_accesskit_node(r.id) {
        r.ctx.accesskit_node_builder(r.id, |node| node.set_label(name));
    }
    r
}

/// Carry out the editor's choice. Accepting links exactly that file to exactly that clip: the
/// differences were shown, so it is forced past them, and the other clips are left alone. Accept
/// All links them together (`media.relinkAll`), so one Undo takes them all back.
pub(crate) fn apply(app: &mut FilmcraftApp, d: &mut LinkMediaDraft, rows: &[Confirmation], choice: Review) {
    let accept: Vec<Confirmation> = match choice {
        Review::Skip(c) => {
            d.skipped_confirm.push((c.item, c.path));
            return;
        }
        Review::Accept(c) => vec![c],
        // one file per clip: the first listed for each
        Review::AcceptAll => rows.iter().enumerate().filter(|(k, c)| rows[..*k].iter().all(|o| o.item != c.item)).map(|(_, c)| c.clone()).collect(),
    };
    let links: Vec<_> = accept.iter().map(|c| json!({"item": c.item, "path": c.path})).collect();
    let (linked, stopped) = match app.session.execute("media.relinkAll", json!({"links": links, "alignTimecode": d.align_timecode})) {
        Ok(r) => (r["relinked"].as_array().map_or(0, Vec::len), r["stopped"].clone()),
        Err(e) => (0, json!({"error": e.to_string()})),
    };
    if let Some(error) = stopped["error"].as_str() {
        d.message = error.to_string();
        if error.contains(filmcraft_engine::relink::SCRIPT_MARKS_RELINK_REVIEW) {
            let p = json!({"item": stopped["item"], "path": stopped["path"], "force": true, "relinkOthers": false, "alignTimecode": d.align_timecode});
            d.pending_script_mark_relink = Some(p);
        }
    }
    app.ui.status = tlf!("Linked {n} clip(s)", n = linked);
}

#[cfg(test)]
mod tests {
    use super::{by_volume, volume_of};

    #[test]
    fn volumes_are_the_mount_the_drive_or_the_share() {
        assert_eq!(volume_of("/Volumes/NAS-02/Show/A/clip.mov"), "/Volumes/NAS-02");
        assert_eq!(volume_of("/media/ed/CARD/DCIM/C0001.MXF"), "/media/ed/CARD");
        assert_eq!(volume_of("/mnt/raid/x.mov"), "/mnt/raid");
        assert_eq!(volume_of("d:\\Footage\\x.mov"), "D:");
        assert_eq!(volume_of("\\\\server\\share\\x.mov"), "//server/share");
        assert_eq!(volume_of("/Users/ed/Movies/x.mov"), "/");
        // a file directly in /Volumes names no volume
        assert_eq!(volume_of("/Volumes/x.mov"), "/");
    }

    #[test]
    fn rows_are_grouped_only_when_they_span_volumes() {
        let one = ["/Volumes/A/1.mov", "/Volumes/A/2.mov"];
        assert!(by_volume(&one, |p| p).1.iter().all(Option::is_none));
        let two = ["/Volumes/A/1.mov", "/Volumes/B/2.mov", "/Volumes/A/3.mov"];
        let (sorted, heads) = by_volume(&two, |p| p);
        assert_eq!(sorted, ["/Volumes/A/1.mov", "/Volumes/A/3.mov", "/Volumes/B/2.mov"]);
        assert_eq!(heads[0], Some(("/Volumes/A".to_string(), 2)));
        assert_eq!(heads[1], None);
        assert_eq!(heads[2], Some(("/Volumes/B".to_string(), 1)));
    }
}
