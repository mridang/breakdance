//! Reads the parameters of a signature on a `dart doc` page into the dump's parameter objects.

use super::super::json::Obj;
use super::context::Cx;
use super::dom::sel;
use super::types::type_text;
use crate::base::html::{Source, has_class};
use scraper::ElementRef;
use scraper::node::Node;
use serde_json::{Value, json};

/// The parameters of a signature in document order. dartdoc writes the braces of named and
/// optional parameters as text between the `span.parameter` elements, so the walk tracks
/// them as it goes. Inside a type or return type, braces belong to a function type.
pub(super) fn params(sig: ElementRef, cx: &mut Cx) -> Vec<Value> {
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
                    (true, _, true) => "requiredNamed",
                    (true, _, false) => "optionalNamed",
                    (false, true, _) => "optionalPositional",
                    _ => "requiredPositional",
                };
                let mut o = Obj::new();
                o.insert("name".into(), json!(name));
                o.insert("kind".into(), json!(kind));
                if let Some(t) = p.select(&sel(".type-annotation")).next() {
                    o.insert("type".into(), json!(type_text(t, cx)));
                }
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
                if let Some(d) = default {
                    o.insert("default".into(), json!(d.trim_start_matches('=').trim()));
                }
                out.push(Value::Object(o));
            }
            _ => {}
        }
    }
    out
}
