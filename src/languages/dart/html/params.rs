//! The parameters of a signature: dartdoc writes the braces of named and optional parameters as
//! text between the `.parameter` elements, so the walk tracks them as it goes.

use super::context::Context;
use super::node::Node;
use super::signature::Signature;
use super::type_text::TypeText;
use crate::languages::dart::package::{Param, ParamKind};
use scraper::ElementRef;
use scraper::node::Node as DomNode;

impl<'a> Signature<'a> {
    const PARAMETER_CLASS: &'static str = "parameter";
    const PARAMETER_NAME: &'static str = ".parameter-name";
    const TYPE_ANNOTATION: &'static str = ".type-annotation";
    const DEFAULT_VALUE: &'static str = ".default-value";

    /// The parameters in document order. Inside a type or a return type, braces belong to a
    /// function type, so those are not parameters.
    pub(crate) fn params(&self, cx: &mut Context) -> Vec<Param> {
        let (mut named, mut optional) = (false, false);
        let mut out = vec![];
        for n in self.node().element().descendants() {
            let in_type = n.ancestors().any(|x| {
                x.value()
                    .as_element()
                    .and_then(|el| el.attr("class"))
                    .is_some_and(|c| {
                        c.split_whitespace()
                            .any(|k| matches!(k, "type-annotation" | "returntype"))
                    })
            });
            match n.value() {
                DomNode::Text(t) => {
                    if in_type {
                        continue;
                    }
                    named = (named || t.contains('{')) && !t.contains('}');
                    optional = (optional || t.contains('[')) && !t.contains(']');
                }
                DomNode::Element(_) => {
                    let Some(p) = ElementRef::wrap(n).map(Node::wrap) else {
                        continue;
                    };
                    let is_param = p.has_class(Self::PARAMETER_CLASS);
                    if !is_param || p.has_class("returntype") || in_type {
                        continue;
                    }
                    let Some(name) = p.first(Self::PARAMETER_NAME).map(|e| e.read()) else {
                        continue;
                    };
                    let required = p.read().starts_with("required ");
                    let kind = match (named, optional, required) {
                        (true, _, true) => ParamKind::RequiredNamed,
                        (true, _, false) => ParamKind::OptionalNamed,
                        (false, true, _) => ParamKind::OptionalPositional,
                        _ => ParamKind::RequiredPositional,
                    };
                    let ty = p
                        .first(Self::TYPE_ANNOTATION)
                        .map(|t| TypeText::new(t).read(cx));
                    let default = p
                        .first(Self::DEFAULT_VALUE)
                        .map(|e| e.read())
                        .or_else(|| p.read().split_once(" = ").map(|(_, d)| d.to_string()));
                    out.push(Param {
                        name,
                        kind,
                        ty,
                        default: default.map(|d| d.trim_start_matches('=').trim().to_string()),
                    });
                }
                _ => {}
            }
        }
        out
    }
}
