//! The project document as a table of objects (IO-57 P1–P2).
//!
//! Learned from a sample (2026-12-02): the root `<PremiereData Version="3">` holds a flat list of
//! objects. Each carries `ObjectID` (a number) or `ObjectUID` (a GUID); objects point at each
//! other with `ObjectRef` (to an `ObjectID`) and `ObjectURef` (to an `ObjectUID`). The index is
//! built once; a duplicate id rejects the whole document. A reference to a missing object
//! resolves to `None`, and the caller reports the element it could not read.

use std::collections::HashMap;

use roxmltree::{Document, Node};

/// Nodes the parser builds at most. The sample has 2 686 elements in 718 KB of text; this bounds
/// a document at the [`super::container::MAX_EXPANDED`] limit with room to spare (about one
/// node per 50 bytes) and stops a document of tiny elements from exhausting memory.
pub(crate) const MAX_NODES: u32 = 16 * 1024 * 1024;

/// Objects indexed by their ids.
pub(crate) struct Objects<'a, 'input> {
    pub root: Node<'a, 'input>,
    by_id: HashMap<&'a str, Node<'a, 'input>>,
    by_uid: HashMap<&'a str, Node<'a, 'input>>,
}

/// Parse the XML strictly: no document type declaration, bounded node count.
pub(crate) fn parse(text: &str) -> Result<Document<'_>, String> {
    let opts = roxmltree::ParsingOptions { allow_dtd: false, nodes_limit: MAX_NODES, ..Default::default() };
    Document::parse_with_options(text.trim_start_matches('\u{feff}'), opts).map_err(|e| e.to_string())
}

impl<'a, 'input> Objects<'a, 'input> {
    /// Index the objects under `root`. A duplicate id is an error.
    pub fn index(root: Node<'a, 'input>) -> Result<Self, String> {
        let mut by_id = HashMap::new();
        let mut by_uid = HashMap::new();
        for node in root.children().filter(Node::is_element) {
            for (attr, map) in [("ObjectID", &mut by_id), ("ObjectUID", &mut by_uid)] {
                if let Some(id) = node.attribute(attr)
                    && map.insert(id, node).is_some()
                {
                    return Err(format!("two objects share the {attr} {id}"));
                }
            }
        }
        Ok(Self { root, by_id, by_uid })
    }

    /// The object `node` points at (`ObjectRef` or `ObjectURef`).
    pub fn target(&self, node: Node<'a, 'input>) -> Option<Node<'a, 'input>> {
        if let Some(id) = node.attribute("ObjectRef") {
            return self.by_id.get(id).copied();
        }
        node.attribute("ObjectURef").and_then(|uid| self.by_uid.get(uid).copied())
    }

    /// The object referenced by the child element `name` of `node`.
    pub fn follow(&self, node: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
        child(node, name).and_then(|c| self.target(c))
    }

    /// The top-level objects named `tag`, in document order.
    pub fn all(&self, tag: &'a str) -> impl Iterator<Item = Node<'a, 'input>> + 'a {
        self.root.children().filter(move |n| n.has_tag_name(tag))
    }
}

/// The first child element named `name`.
pub(crate) fn child<'a, 'input>(node: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
    node.children().find(|c| c.has_tag_name(name))
}

/// The element at the end of `path` (child names) below `node`.
pub(crate) fn path<'a, 'input>(node: Node<'a, 'input>, path: &[&str]) -> Option<Node<'a, 'input>> {
    path.iter().try_fold(node, |n, name| child(n, name))
}

/// The trimmed text of the element at `names` below `node`.
pub(crate) fn text<'a>(node: Node<'a, '_>, names: &[&str]) -> Option<&'a str> {
    path(node, names).and_then(|n| n.text()).map(str::trim)
}

/// The integer at `names` below `node`.
pub(crate) fn int(node: Node<'_, '_>, names: &[&str]) -> Option<i64> {
    text(node, names).and_then(|t| t.parse().ok())
}

/// The child elements of the element at `names` (list containers such as `Tracks`).
pub(crate) fn items<'a, 'input>(node: Node<'a, 'input>, names: &[&str]) -> Vec<Node<'a, 'input>> {
    path(node, names).map(|n| n.children().filter(Node::is_element).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_resolve_by_id_and_uid_and_duplicates_are_refused() {
        let text = r#"<PremiereData Version="3"><A ObjectID="1"><Ref ObjectURef="u"/></A><B ObjectUID="u"><Name>b</Name></B></PremiereData>"#;
        let doc = parse(text).unwrap();
        let objects = Objects::index(doc.root_element()).unwrap();
        let a = objects.all("A").next().unwrap();
        let b = objects.follow(a, "Ref").unwrap();
        assert_eq!(text_of(b), Some("b"));
        let dup = r#"<PremiereData><A ObjectID="1"/><B ObjectID="1"/></PremiereData>"#;
        let doc = parse(dup).unwrap();
        assert!(Objects::index(doc.root_element()).is_err());
    }

    fn text_of<'a>(n: Node<'a, '_>) -> Option<&'a str> {
        text(n, &["Name"])
    }

    #[test]
    fn document_type_declarations_are_refused() {
        assert!(parse(r#"<!DOCTYPE x [<!ENTITY a "b">]><PremiereData/>"#).is_err());
    }
}
