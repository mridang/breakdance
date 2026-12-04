//! Reads one rendered object, and its members recursively, into an intermediate record.

use super::*;

/// Reads one `div.doc-object` (and, recursively, its members). Returns its dotted path.
pub(super) fn read_object(el: ElementRef, in_class: bool) -> Option<(String, Item)> {
    let kind = kind_of_object(&el)?;
    let path = object_path(&el, kind)?;
    let (sig, labels) = match heading(&el) {
        Some(h) => (
            h.select(&sel("code"))
                .next()
                .map(|e| Source::Text.read(e))
                .unwrap_or_default(),
            h.select(&sel("span.doc-labels small.doc-label"))
                .map(|e| Source::Text.read(e))
                .collect::<Vec<_>>(),
        ),
        None => (String::new(), vec![]),
    };
    let mut item = Item {
        kind,
        labels: labels.clone(),
        docs: docs_of(&el),
        ..Default::default()
    };
    match kind {
        "class" => item.bases = bases_of(&el),
        "function" => {
            let (params, returns) = parse_callable(&sig);
            item.params = params;
            item.returns = returns;
            if in_class && !labels.iter().any(|l| l == "staticmethod") {
                item.params.insert(
                    0,
                    RawParam {
                        name: "self".into(),
                        kind: "positional or keyword",
                        ann: None,
                        default: None,
                    },
                );
            }
        }
        "attribute" if labels.iter().any(|l| l == "property") => {
            item.kind = "function";
            item.returns = parse_attribute(&sig).0;
        }
        "attribute" => {
            let (ann, value) = parse_attribute(&sig);
            item.annotation = ann;
            item.value = value;
        }
        _ => {}
    }
    if matches!(kind, "module" | "class") {
        let mut kids = vec![];
        child_objects(el, &mut kids);
        for kid in kids {
            if let Some((p, child)) = read_object(kid, kind == "class") {
                item.members.insert(last_name(&p).to_string(), child);
            }
        }
    }
    Some((path, item))
}
