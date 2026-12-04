//! Reads the parameters of a signature on a `dart doc` page into typed parameters.

use super::context::Cx;
use super::dom::sel;
use super::sig::{Param, ParamKind};
use super::types::type_text;
use crate::base::html::{Source, has_class};
use scraper::ElementRef;
use scraper::node::Node;

/// The parameters of a signature in document order. dartdoc writes the braces of named and
/// optional parameters as text between the `span.parameter` elements, so the walk tracks
/// them as it goes. Inside a type or return type, braces belong to a function type.
pub(super) fn params(sig: ElementRef, cx: &mut Cx) -> Vec<Param> {
    let (mut named, mut optional) = (false, false);
    let mut out = vec![];
    for n in sig.descendants() {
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
            Node::Text(t) => {
                if in_type {
                    continue;
                }
                named = (named || t.contains('{')) && !t.contains('}');
                optional = (optional || t.contains('[')) && !t.contains(']');
            }
            Node::Element(_) => {
                let Some(p) = ElementRef::wrap(n) else {
                    continue;
                };
                if !has_class(&p, "parameter") || has_class(&p, "returntype") || in_type {
                    continue;
                }
                let Some(name) = p
                    .select(&sel(".parameter-name"))
                    .next()
                    .map(|e| Source::Text.read(e))
                else {
                    continue;
                };
                let required = Source::Text.read(p).starts_with("required ");
                let kind = match (named, optional, required) {
                    (true, _, true) => ParamKind::RequiredNamed,
                    (true, _, false) => ParamKind::OptionalNamed,
                    (false, true, _) => ParamKind::OptionalPositional,
                    _ => ParamKind::RequiredPositional,
                };
                let ty = p
                    .select(&sel(".type-annotation"))
                    .next()
                    .map(|t| type_text(t, cx));
                let default = p
                    .select(&sel(".default-value"))
                    .next()
                    .map(|e| Source::Text.read(e))
                    .or_else(|| {
                        Source::Text
                            .read(p)
                            .split_once(" = ")
                            .map(|(_, d)| d.to_string())
                    });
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
