//! Declaration collection for the phpDocumentor reader: the class-like, function and constant
//! nodes of the project tree, and the first declaration of each class-like name.

use crate::model::*;
use crate::php::phpdoc::names::*;
use crate::php::phpdoc::tree::*;

/// The class-like, function and constant declarations of the project, each with the path of the
/// file it was found in, in document order.
pub(crate) type Declarations<'a> = (
    Vec<(&'a str, &'a Node)>,
    Vec<(&'a str, &'a Node)>,
    Vec<(&'a str, &'a Node)>,
);

/// Collects the declarations of every `file` element of the project tree.
pub(crate) fn collect_declarations(project: &Node) -> Declarations<'_> {
    let mut decls: Vec<(&str, &Node)> = vec![];
    let mut functions: Vec<(&str, &Node)> = vec![];
    let mut constants: Vec<(&str, &Node)> = vec![];
    for file in project.all("file") {
        let path = file.attr("path");
        for node in &file.children {
            match node.name.as_str() {
                "class" | "interface" | "trait" | "enum" => decls.push((path, node)),
                "function" => functions.push((path, node)),
                "constant" => constants.push((path, node)),
                _ => {}
            }
        }
    }
    (decls, functions, constants)
}

/// Keeps the first class-like declaration of each name, with its qualified name. A node without a
/// name, and a repeated name, are recorded as unresolved.
pub(crate) fn unique_declarations<'a>(
    decls: Vec<(&'a str, &'a Node)>,
    unresolved: &mut Vec<Unresolved>,
) -> Vec<(&'a str, &'a Node, String)> {
    let mut seen = std::collections::BTreeSet::new();
    let mut uniq: Vec<(&str, &Node, String)> = vec![];
    for (path, node) in decls {
        let fq = fqsen(node);
        if fq.is_empty() {
            unresolved.push(Unresolved {
                symbol: None,
                reason: format!("unnamed <{}> in {path} skipped", node.name),
            });
        } else if seen.insert(fq.to_ascii_lowercase()) {
            uniq.push((path, node, fq));
        } else {
            unresolved.push(Unresolved {
                symbol: Some(fq),
                reason: "declared more than once in the input; first declaration kept".into(),
            });
        }
    }
    uniq
}
