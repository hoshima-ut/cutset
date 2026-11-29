//! Media imported while Home shows, by any route (its Import box, Cmd+I, the command search, the
//! File menu), becomes a sequence in the shape chosen on Home and opens in Edit (#61). Without
//! this, the import filled the Project panel of an empty project and Home looked as if nothing
//! had happened.

use std::collections::BTreeSet;

use serde_json::json;

use crate::FilmcraftApp;

/// What Home saw on its last pass: the pass number, the project file, and its media items.
#[derive(Clone, Default)]
pub struct Seen {
    pass: u64,
    project: Option<String>,
    media: BTreeSet<u64>,
}

fn media(app: &FilmcraftApp) -> BTreeSet<u64> {
    app.session.project.items.iter().filter(|(_, i)| i.as_media().is_some()).map(|(id, _)| id.0).collect()
}

/// Call once per Home pass, before Home handles its clicks. Media that arrived since Home's
/// previous pass, in the same project, opens in Edit: in a new sequence when none is open.
pub(super) fn follow(app: &mut FilmcraftApp, ctx: &egui::Context) {
    let now = Seen { pass: ctx.cumulative_pass_nr(), project: app.session.path.clone(), media: media(app) };
    let before = app.home_import_seen.replace(now.clone());
    // only a change seen pass to pass on Home, in the same project, counts: coming back to Home
    // or opening another project starts a new baseline
    let Some(before) = before.filter(|b| b.pass + 1 == now.pass && b.project == now.project) else { return };
    let new: Vec<u64> = now.media.difference(&before.media).copied().collect();
    let Some(&first) = new.first() else { return };
    if app.session.active_sequence().is_none() {
        let params = crate::sequence_shape::with_shape(app, first, json!({"fromItems": new}));
        if let Err(e) = app.session.execute("file.newSequence", params) {
            app.ui.status = e.to_string();
            return;
        }
    }
    app.ui.mode = crate::state::Mode::Edit;
}
