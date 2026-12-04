//! Names and locations of phpDocumentor nodes: the fully qualified name and the source location.

use crate::model::*;
use crate::php::phpdoc::tree::*;

/// The fully qualified name of a node with its leading backslash dropped, built from its namespace
/// and name when no full name is given.
pub(crate) fn fqsen(node: &Node) -> String {
    let full = node.child_text("full_name");
    let full = if full.is_empty() {
        format!("{}\\{}", node.attr("namespace"), node.child_text("name"))
    } else {
        full
    };
    full.trim_start_matches('\\').to_string()
}

/// The file and line of a node.
pub(crate) fn location(file: &str, node: &Node) -> Option<Location> {
    Some(Location {
        file: file.to_string(),
        line: node.line(),
    })
}
