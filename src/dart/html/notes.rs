//! The notes a `dart doc` read leaves behind: names the pages use without a link.

use super::super::json::{BUILTINS, Obj};
use super::context::{Cx, arr};
use super::dom::sel;
use super::keywords::SKIP;
use crate::base::html::Source;
use crate::model::Unresolved;
use scraper::ElementRef;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Notes the names the pages leave unlinked. A library-private name becomes a stub hidden
/// declaration, since it is not documented. Any other name is noted as having no link, so that its
/// origin stays unknown.
pub(super) fn unlinked_notes(
    root: &mut Obj,
    cx: &Cx,
    docs: &[ElementRef],
    prefix: &str,
    notes: &mut Vec<Unresolved>,
) {
    let declared: BTreeSet<String> = [
        "classes",
        "mixins",
        "enums",
        "extensions",
        "extensionTypes",
        "typedefs",
    ]
    .iter()
    .flat_map(|k| {
        root.get(*k)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|d| d.get("name").and_then(Value::as_str).map(String::from))
    })
    .collect();
    let mut tparams = cx.tparams.clone();
    tparams.extend(docs.iter().flat_map(|d| {
        d.select(&sel("h1 .type-parameter"))
            .filter_map(|p| {
                Source::Text
                    .read(p)
                    .split_whitespace()
                    .next()
                    .map(String::from)
            })
            .collect::<Vec<_>>()
    }));
    let mut note_names = vec![];
    for n in &cx.unlinked {
        if declared.contains(n)
            || cx.refs.contains_key(n)
            || BUILTINS.contains(&n.as_str())
            || SKIP.contains(&n.as_str())
            || tparams.contains(n)
        {
            continue;
        }
        if n.starts_with('_') {
            let mut o = Obj::new();
            o.insert("name".into(), json!(n));
            o.insert("kind".into(), json!("class"));
            o.insert("exported".into(), json!(false));
            o.insert("declaredIn".into(), json!(prefix));
            for k in ["constructors", "methods", "getters", "setters", "fields"] {
                o.insert(k.into(), json!([]));
            }
            arr(root, "hidden", o);
            notes.push(Unresolved {
                symbol: Some(format!("{prefix}#{n}")),
                reason:
                    "library-private type named by the public API; not documented, so only a stub"
                        .into(),
            });
        } else {
            note_names.push(n.clone());
        }
    }
    for n in note_names {
        notes.push(Unresolved {
            symbol: None,
            reason: format!(
                "type `{n}` has no link in the docs: unexported in this package or a dependency; \
                origin unknown"
            ),
        });
    }
}
