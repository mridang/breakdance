//! The mkdocstrings-python dialect: its page layout (declared with the shared `LayoutDialect`), its
//! signature parts, and the refinements the layout cannot express (a property reads as a function,
//! and a method gets an implicit `self`).

use super::model::{ArgKind, Parameter, PySig};
use super::signature::{Attribute, Callable};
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
                let (params, returns) = Callable(sig).split();
                PySig {
                    params,
                    returns,
                    ..Default::default()
                }
            }
            "attribute" if labels.iter().any(|l| l == "property") => PySig {
                returns: Attribute(sig).split().0,
                ..Default::default()
            },
            "attribute" => {
                let (annotation, value) = Attribute(sig).split();
                PySig {
                    annotation,
                    value,
                    ..Default::default()
                }
            }
            _ => PySig::default(),
        }
    }

    /// Refines one entry once it is read. A function nested in a class gets the implicit receiver
    /// in front of its parameters, unless it is static. An attribute labelled `property` becomes a
    /// function, whose return type is its annotation.
    fn refine(&self, e: Entry<PySig>, parent_kind: Option<&str>) -> Entry<PySig> {
        let property = e.labels.iter().any(|l| l == "property");
        let staticmethod = e.labels.iter().any(|l| l == "staticmethod");
        match e.kind {
            "function" if parent_kind == Some("class") && !staticmethod => Entry {
                sig: PySig {
                    params: std::iter::once(Parameter::receiver())
                        .chain(e.sig.params)
                        .collect(),
                    ..e.sig
                },
                ..e
            },
            "attribute" if property => Entry {
                kind: "function",
                ..e
            },
            _ => e,
        }
    }
}

impl PyDialect {
    /// Reads the objects of one rendered page, refined by the dialect as each is read.
    pub(super) fn read_page(text: &str) -> Result<Vec<Entry<PySig>>> {
        let reader = Reader { dialect: PyDialect };
        reader.objects(&Page::parse(text))
    }
}

impl Parameter {
    /// The implicit `self` a method takes in front of its declared parameters.
    fn receiver() -> Self {
        Parameter {
            name: "self".into(),
            kind: ArgKind::PositionalOrKeyword,
            annotation: None,
            default: None,
        }
    }
}
