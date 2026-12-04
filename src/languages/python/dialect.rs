//! The mkdocstrings-python dialect: its page layout (declared with the shared `LayoutDialect`), its
//! signature parts, and the refinements the layout cannot express (a property reads as a function,
//! and a method gets an implicit `self`).

use super::model::{ArgKind, Parameter, PySig};
use super::signature;
use crate::base::html::{Entry, Layout, LayoutDialect, Page, Reader};
use anyhow::Result;

/// The mkdocstrings-python dialect.
pub(super) struct PyDialect;

impl LayoutDialect for PyDialect {
    /// The mkdocstrings-python page layout: the object wrapper, its kinds, labels and bases.
    const LAYOUT: Layout = Layout {
        object: "div.doc-object",
        kinds: &[
            ("doc-module", "module"),
            ("doc-class", "class"),
            ("doc-function", "function"),
            ("doc-attribute", "attribute"),
        ],
        anchors: &[("module", "a[id]")],
        heading: "h1, h2, h3, h4, h5, h6",
        signature: "code",
        labels: "span.doc-labels small.doc-label",
        contents: "doc-contents",
        docs_skip: ".doc-children, .doc-class-bases, table, :has(.doc-section-title)",
        bases: "p.doc-class-bases code",
        nests_in: &["module", "class"],
    };
    /// The parsed signature each object carries.
    type Sig = PySig;

    /// Parses an object's signature text by its kind: a function's parameters and return type, a
    /// property's return type, or an attribute's annotation and value.
    fn parse_sig(&self, kind: &str, sig: &str, labels: &[String]) -> PySig {
        match kind {
            "function" => {
                let (params, returns) = signature::callable(sig);
                PySig {
                    params,
                    returns,
                    ..Default::default()
                }
            }
            "attribute" if labels.iter().any(|l| l == "property") => PySig {
                returns: signature::attribute(sig).0,
                ..Default::default()
            },
            "attribute" => {
                let (annotation, value) = signature::attribute(sig);
                PySig {
                    annotation,
                    value,
                    ..Default::default()
                }
            }
            _ => PySig::default(),
        }
    }
}

/// Reads the objects of one rendered page, refined: the entries the layout yields, with the
/// refinements the parent kind decides applied to every entry.
pub(super) fn read_page(text: &str) -> Result<Vec<Entry<PySig>>> {
    let reader = Reader { dialect: PyDialect };
    Ok(refine_all(reader.objects(&Page::parse(text))?, None))
}

/// Refines a list of sibling entries that nest in an object of kind `parent`.
fn refine_all(entries: Vec<Entry<PySig>>, parent: Option<&str>) -> Vec<Entry<PySig>> {
    entries.into_iter().map(|e| refine(e, parent)).collect()
}

/// Refines one entry and its members. A function nested in a class gets the implicit receiver in
/// front of its parameters, unless it is static. An attribute labelled `property` becomes a
/// function, whose return type is its annotation.
fn refine(e: Entry<PySig>, parent: Option<&str>) -> Entry<PySig> {
    let read_kind = e.kind;
    let members = refine_all(e.members, Some(read_kind));
    let property = e.labels.iter().any(|l| l == "property");
    let staticmethod = e.labels.iter().any(|l| l == "staticmethod");
    match read_kind {
        "function" if parent == Some("class") && !staticmethod => Entry {
            sig: PySig {
                params: std::iter::once(receiver()).chain(e.sig.params).collect(),
                ..e.sig
            },
            members,
            ..e
        },
        "attribute" if property => Entry {
            kind: "function",
            members,
            ..e
        },
        _ => Entry { members, ..e },
    }
}

/// The implicit `self` a method takes in front of its declared parameters.
fn receiver() -> Parameter {
    Parameter {
        name: "self".into(),
        kind: ArgKind::PositionalOrKeyword,
        annotation: None,
        default: None,
    }
}
