//! Premiere Pro project files (`.prproj`), read as a new project (IO-57).
//!
//! Specification: `docs/specs/media-delivery/prproj案件の読込/`. There is no published format; the
//! structure was learned from a project saved by the editor and handed to us (no proprietary app
//! was operated and no other reader was consulted; the sample itself is not committed because it
//! names a person's home folder). The reader:
//!
//! 1. expands the gzip container within the design's limits ([`container`]);
//! 2. parses the XML strictly and indexes its objects ([`objects`]);
//! 3. checks the project version against [`VERSIONS`] and refuses others, naming the version;
//! 4. builds bins, media and sequences ([`build`]) and reports, with element keys and places,
//!    what it does not reproduce yet (transitions, speed changes, effects).
//!
//! It never returns a partial project: limits and structural errors are [`crate::Error`]s.

mod build;
pub(crate) mod container;
mod objects;

use crate::{Error, Format, ImportOptions, Imported, Report};

/// The root element and its version, as in the sample.
const ROOT: &str = "PremiereData";
/// Project versions read and checked against a sample: (`Project/@Version`, the sample's sha256,
/// date checked). The version is read from the `Project` object that carries `ObjectID`.
pub(crate) const VERSIONS: [(&str, &str, &str); 1] = [("45", "1005a961f6b85acca668376b3981969e2f2156e54cfab848743c1d3d33fa949f", "2026-12-02")];

/// Whether `bytes` and `extension` look like a project file: the gzip header and a `prproj`
/// extension (the content is checked by [`import`]).
pub(crate) fn sniff(bytes: &[u8], extension: Option<&str>) -> bool {
    bytes.starts_with(&container::GZIP_MAGIC) && extension.is_some_and(|e| e.trim_start_matches('.').eq_ignore_ascii_case("prproj"))
}

/// Read a project file into a project fragment.
pub(crate) fn import(bytes: &[u8], opts: &ImportOptions) -> crate::Result<(Imported, Report)> {
    let fail = |message: String| Error::parse(Format::Prproj, message);
    let text = container::expand(bytes).map_err(|e| fail(e.to_string()))?;
    let doc = objects::parse(&text).map_err(|e| fail(format!("the project text is not valid XML: {e}")))?;
    let root = doc.root_element();
    if !root.has_tag_name(ROOT) {
        return Err(fail(format!("unexpected root element <{}>; save the project again or export XML from the editor", root.tag_name().name())));
    }
    let objects = objects::Objects::index(root).map_err(fail)?;
    let project = objects.all("Project").find(|p| p.attribute("ObjectID").is_some());
    let version = project.and_then(|p| p.attribute("Version")).unwrap_or("");
    if !VERSIONS.iter().any(|(v, _, _)| *v == version) {
        return Err(fail(format!(
            "project version {version:?} has not been checked yet (checked: {}); export XML (Final Cut Pro XML) from the editor and open that instead",
            VERSIONS.iter().map(|(v, _, _)| *v).collect::<Vec<_>>().join(", ")
        )));
    }
    let name = opts.name.clone().unwrap_or_else(|| "Imported project".into());
    let mut report = Report::default();
    let mut imported = build::build(&objects, &name, &mut report)?;
    crate::bound_start_timecodes(&mut imported, &mut report);
    Ok((imported, report))
}
