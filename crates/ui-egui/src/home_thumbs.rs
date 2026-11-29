//! Home's project pictures: the frame at the playhead of a project, saved when the editor leaves it
//! (going to Home or closing the project) and shown on Home next to its name. A JPEG per project
//! in `home-thumbs/` beside the preferences, named by a stable hash of the project path, with the
//! project's facts (`home_facts`) in a JSON file of the same name.

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::FilmcraftApp;

/// Widest picture kept as a texture, in pixels.
const MAX_WIDTH: u32 = 960;

/// FNV-1a of the project path: stable across runs and Rust versions, unlike `DefaultHasher`.
pub fn key(project: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in project.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn dir(app: &FilmcraftApp) -> Option<PathBuf> {
    app.session.prefs_path.as_ref().and_then(|p| p.parent()).map(|d| d.join("home-thumbs"))
}

/// Where `project`'s picture is kept.
pub fn file_for(app: &FilmcraftApp, project: &str) -> Option<PathBuf> {
    dir(app).map(|d| d.join(format!("{}.jpg", key(project))))
}

/// Where `project`'s facts (sequence, playhead, length, rate, missing media, last opened) are kept.
pub fn facts_file(app: &FilmcraftApp, project: &str) -> Option<PathBuf> {
    dir(app).map(|d| d.join(format!("{}.json", key(project))))
}

/// Save the open project's frame at the playhead, if it has a file and a sequence. Failures only
/// cost the picture, so they are logged, not shown.
pub fn capture(app: &mut FilmcraftApp) {
    let Some(project) = app.session.path.clone() else { return };
    if app.session.active_sequence().is_none() {
        return;
    }
    let Some(file) = file_for(app, &project) else { return };
    if let Some(d) = file.parent()
        && let Err(e) = std::fs::create_dir_all(d)
    {
        log::warn!("home picture folder: {e}");
        return;
    }
    save_facts(app, &project);
    let params = json!({"path": file.to_string_lossy(), "format": "jpeg", "target": "program"});
    let before = app.session.events.len();
    if let Err(e) = app.session.execute("file.exportFrame", params) {
        log::info!("no home picture for {project}: {e}");
    }
    // the picture is bookkeeping, not something the editor did: no "Exported frame" toast
    let mut kept = app.session.events.split_off(before.min(app.session.events.len()));
    kept.retain(|event| !matches!(event, filmcraft_engine::Event::Toast { .. }));
    app.session.events.extend(kept);
}

fn save_facts(app: &FilmcraftApp, project: &str) {
    let (Some(facts), Some(file)) = (crate::home_facts::collect(&app.session, crate::home_facts::now()), facts_file(app, project)) else { return };
    let written = serde_json::to_vec_pretty(&facts).map_err(|e| e.to_string()).and_then(|b| std::fs::write(&file, b).map_err(|e| e.to_string()));
    if let Err(e) = written {
        log::warn!("home facts for {project}: {e}");
    }
}

/// Keep a newer media check result in `project`'s saved facts, so the next Home shows it first.
/// A project without saved facts has nothing to update.
pub fn save_missing(app: &FilmcraftApp, project: &str, missing: usize) {
    let Some(file) = facts_file(app, project) else { return };
    let Some(facts) = crate::home_facts::load(&file).filter(|f| f.missing_media != missing) else { return };
    let next = crate::home_facts::ProjectFacts { missing_media: missing, ..facts };
    let written = serde_json::to_vec_pretty(&next).map_err(|e| e.to_string()).and_then(|b| std::fs::write(&file, b).map_err(|e| e.to_string()));
    if let Err(e) = written {
        log::warn!("home facts for {project}: {e}");
    }
}

/// The facts last saved for `project`, if any, read once per file version.
pub fn facts(app: &FilmcraftApp, ctx: &egui::Context, project: &str) -> Option<crate::home_facts::ProjectFacts> {
    let file = facts_file(app, project)?;
    let modified = std::fs::metadata(&file).and_then(|m| m.modified()).ok()?;
    let id = egui::Id::unique(("home-facts", key(project)));
    if let Some((when, facts)) = ctx.data(|d| d.get_temp::<(std::time::SystemTime, crate::home_facts::ProjectFacts)>(id))
        && when == modified
    {
        return Some(facts);
    }
    let facts = crate::home_facts::load(&file)?;
    ctx.data_mut(|d| d.insert_temp(id, (modified, facts.clone())));
    Some(facts)
}

/// The picture of `project` as a texture, decoded once per file version.
pub fn texture(app: &FilmcraftApp, ctx: &egui::Context, project: &str) -> Option<egui::TextureHandle> {
    let file = file_for(app, project)?;
    let modified = std::fs::metadata(&file).and_then(|m| m.modified()).ok()?;
    let id = egui::Id::unique(("home-thumb", key(project)));
    if let Some((when, texture)) = ctx.data(|d| d.get_temp::<(std::time::SystemTime, egui::TextureHandle)>(id))
        && when == modified
    {
        return Some(texture);
    }
    let texture = load(ctx, &file)?;
    ctx.data_mut(|d| d.insert_temp(id, (modified, texture.clone())));
    Some(texture)
}

fn load(ctx: &egui::Context, file: &Path) -> Option<egui::TextureHandle> {
    let bytes = std::fs::read(file).ok()?;
    let mut image = image::load_from_memory(&bytes).ok()?.into_rgba8();
    if image.width() > MAX_WIDTH {
        let h = (u64::from(image.height()) * u64::from(MAX_WIDTH) / u64::from(image.width())) as u32;
        image = image::imageops::thumbnail(&image, MAX_WIDTH, h.max(1));
    }
    let size = [image.width() as usize, image.height() as usize];
    let colour = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    Some(ctx.load_texture(format!("home-thumb-{}", file.display()), colour, egui::TextureOptions::LINEAR))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_stable_and_tell_projects_apart() {
        assert_eq!(key("/a/b.fcproj"), key("/a/b.fcproj"));
        assert_ne!(key("/a/b.fcproj"), key("/a/c.fcproj"));
        assert_eq!(key("/a/b.fcproj").len(), 16);
    }

    #[test]
    fn capturing_the_picture_does_not_change_the_project() {
        let dir = std::env::temp_dir().join(format!("cutset-home-thumb-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut session = filmcraft_engine::Session::default();
        session.execute("file.openDemoProject", json!({})).unwrap();
        let project = dir.join("demo.fcproj");
        session.execute("file.saveAs", json!({"path": project.to_string_lossy()})).unwrap();
        session.prefs_path = Some(dir.join("preferences.json"));
        let mut app = FilmcraftApp::new(session);
        assert!(!app.session.is_dirty());
        capture(&mut app);
        assert!(!app.session.is_dirty(), "the picture is not an edit");
        assert!(!app.session.events.iter().any(|e| matches!(e, filmcraft_engine::Event::Toast { .. })), "no toast for the picture");
        let file = file_for(&app, &project.to_string_lossy()).unwrap();
        assert!(file.exists(), "the frame was saved");
        let facts = crate::home_facts::load(&facts_file(&app, &project.to_string_lossy()).unwrap()).expect("the facts were saved");
        assert!(!facts.sequence.is_empty(), "{facts:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
