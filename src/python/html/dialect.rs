//! The mkdocstrings-python dialect: its page layout, its signature parts, and the refinements the
//! shared reader does not know (a property reads as a function, a method gets an implicit `self`).

use super::params::{ArgKind, Parameter, parse_attribute, parse_callable};
use crate::base::html::{Entry, Layout, LayoutDialect};

/// A Python object's signature: a callable's parameters and return type, or an attribute's
/// annotation and value. A property keeps its annotation as its return type.
#[derive(Default)]
pub(super) struct PySig {
    pub(super) params: Vec<Parameter>,
    pub(super) returns: Option<String>,
    pub(super) annotation: Option<String>,
    pub(super) value: Option<String>,
}

/// The mkdocstrings-python dialect.
pub(super) struct PyDialect;

impl LayoutDialect for PyDialect {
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
    type Sig = PySig;

    fn parse_sig(&self, kind: &str, sig: &str, labels: &[String]) -> PySig {
        match kind {
            "function" => {
                let (params, returns) = parse_callable(sig);
                PySig {
                    params,
                    returns,
                    ..Default::default()
                }
            }
            "attribute" if labels.iter().any(|l| l == "property") => PySig {
                returns: parse_attribute(sig).0,
                ..Default::default()
            },
            "attribute" => {
                let (annotation, value) = parse_attribute(sig);
                PySig {
                    annotation,
                    value,
                    ..Default::default()
                }
            }
            _ => PySig::default(),
        }
    }

    fn refine(&self, entry: &mut Entry<PySig>, parent_kind: Option<&str>) {
        let property = entry.labels.iter().any(|l| l == "property");
        let staticmethod = entry.labels.iter().any(|l| l == "staticmethod");
        match entry.kind {
            "function" if parent_kind == Some("class") && !staticmethod => {
                entry.sig.params.insert(
                    0,
                    Parameter {
                        name: "self".into(),
                        kind: ArgKind::PositionalOrKeyword,
                        annotation: None,
                        default: None,
                    },
                );
            }
            "attribute" if property => entry.kind = "function",
            _ => {}
        }
    }
}
