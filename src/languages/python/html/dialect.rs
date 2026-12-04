//! The mkdocstrings-python dialect: its page layout, its signature parts, and the refinements the
//! shared reader does not know (a property reads as a function, a method gets an implicit `self`).

use super::arg_kind::ArgKind;
use super::parameter::Parameter;
use super::py_sig::PySig;
use super::signature::Signature;
use crate::base::html::{Entry, Layout, LayoutDialect};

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
                let (params, returns) = Signature(sig).callable();
                PySig {
                    params,
                    returns,
                    ..Default::default()
                }
            }
            "attribute" if labels.iter().any(|l| l == "property") => PySig {
                returns: Signature(sig).attribute().0,
                ..Default::default()
            },
            "attribute" => {
                let (annotation, value) = Signature(sig).attribute();
                PySig {
                    annotation,
                    value,
                    ..Default::default()
                }
            }
            _ => PySig::default(),
        }
    }

    fn refine(&self, entry: Entry<PySig>, parent_kind: Option<&str>) -> Entry<PySig> {
        let property = entry.labels.iter().any(|l| l == "property");
        let staticmethod = entry.labels.iter().any(|l| l == "staticmethod");
        match entry.kind {
            "function" if parent_kind == Some("class") && !staticmethod => {
                let self_param = Parameter {
                    name: "self".into(),
                    kind: ArgKind::PositionalOrKeyword,
                    annotation: None,
                    default: None,
                };
                Entry {
                    sig: PySig {
                        params: std::iter::once(self_param)
                            .chain(entry.sig.params)
                            .collect(),
                        ..entry.sig
                    },
                    ..entry
                }
            }
            "attribute" if property => Entry {
                kind: "function",
                ..entry
            },
            _ => entry,
        }
    }
}
