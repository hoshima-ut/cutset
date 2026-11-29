//! How many media files of a saved project are missing, read from the project file without
//! opening it (Home's media check, `docs/architecture/editor-ux.md`). The caller reads the file and
//! says whether a path exists, so this works off the UI thread and on any host; the count is the
//! one [`crate::relink::scan`] gives as `missing` once the project is open (offline media and
//! missing proxies are not counted).

use filmcraft_project::{ItemKind, MediaRef};

/// The largest project file the check reads, as opening does.
pub const MAX_PROJECT_BYTES: u64 = filmcraft_format::MAX_PROJECT_BYTES;

/// Media files checked in one project at most: a check of a larger project stops there.
pub const MAX_CHECKED: usize = 20_000;

/// The number of missing media files of the project in `bytes`, saved at `project`: each stored
/// media path is taken from the project's folder ([`crate::doc_path::resolve`]; a path opening
/// would refuse counts as missing) and checked with `exists`. `None` when `stop` turned true
/// before the check ended. An unreadable project is an error with the reason.
pub fn missing_media(bytes: &[u8], project: &std::path::Path, exists: impl Fn(&str) -> bool, stop: impl Fn() -> bool) -> Result<Option<usize>, String> {
    let loaded = filmcraft_format::decode(bytes).map_err(|e| e.to_string())?;
    let mut missing = 0;
    let files = loaded.project.items.values().filter_map(|it| match &it.kind {
        ItemKind::Media(m) if !m.offline => match &m.media {
            MediaRef::File { path } => Some(path.clone()),
            _ => None,
        },
        _ => None,
    });
    for path in files.take(MAX_CHECKED) {
        if stop() {
            return Ok(None);
        }
        if !crate::doc_path::resolve(&path, Some(project)).is_ok_and(|file| exists(&file)) {
            missing += 1;
        }
    }
    Ok(Some(missing))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media_test_util::{make_movie, session_with, tmp_dir};
    use filmcraft_media::DemoScene;
    use serde_json::json;

    fn exists(p: &str) -> bool {
        std::path::Path::new(p).exists()
    }

    #[test]
    fn a_moved_file_counts_as_missing_without_opening_the_project() {
        let root = tmp_dir("media-check");
        let (a, b) = (root.join("a.mov"), root.join("b.mov"));
        make_movie(&a, DemoScene::Aurora, 64, 36, 4);
        make_movie(&b, DemoScene::CityNight, 64, 36, 4);
        let (mut s, _, _) = session_with(&[&a, &b]);
        let project = root.join("p.fcproj");
        s.execute("file.save", json!({"path": project.to_string_lossy()})).unwrap();
        let bytes = std::fs::read(&project).unwrap();
        let before = missing_media(&bytes, &project, exists, || false).unwrap().unwrap();
        std::fs::remove_file(&b).unwrap();
        let after = missing_media(&bytes, &project, exists, || false).unwrap().unwrap();
        assert!(after > before, "{before} then {after}");
        // the same count the open project reports
        let mut opened = crate::Session::default();
        let r = opened.execute("file.open", json!({"path": project.to_string_lossy()})).unwrap();
        assert_eq!(r["missingMedia"].as_u64(), Some(after as u64), "{r}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_stopped_check_has_no_count_and_a_broken_file_says_why() {
        let root = tmp_dir("media-check-stop");
        let a = root.join("a.mov");
        make_movie(&a, DemoScene::Aurora, 64, 36, 4);
        let (mut s, _, _) = session_with(&[&a]);
        let project = root.join("p.fcproj");
        s.execute("file.save", json!({"path": project.to_string_lossy()})).unwrap();
        let bytes = std::fs::read(&project).unwrap();
        assert_eq!(missing_media(&bytes, &project, exists, || true).unwrap(), None);
        assert!(missing_media(b"{ not a project", &project, exists, || false).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
