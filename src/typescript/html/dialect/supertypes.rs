//! Reads the supertypes of a class or interface page from its hierarchy and panels.

use super::*;

/// One supertype: its relation, its text and the page ids its links point at.
fn supertype(relation: &str, li: ElementRef) -> serde_json::Value {
    let targets: Vec<String> = all(li, "a")
        .iter()
        .filter_map(|a| a.value().attr("href"))
        .filter_map(|h| {
            h.rsplit('/')
                .next()?
                .strip_suffix(".html")
                .map(str::to_string)
        })
        .collect();
    json!({"relation": relation, "text": own_text(li, &["ul"]), "targets": targets})
}

/// The supertypes of the page, without duplicates of the same relation and text.
pub(crate) fn supertypes(p: &HtmlPage, root: ElementRef) -> Vec<serde_json::Value> {
    let mut found = vec![];
    for target in all(root, "section.tsd-hierarchy span.tsd-hierarchy-target") {
        if Source::Text.read(target) != p.name {
            continue;
        }
        let base_item = target
            .parent()
            .and_then(|n| n.parent())
            .and_then(|n| n.parent())
            .and_then(ElementRef::wrap)
            .filter(|li| has_class(li, "tsd-hierarchy-item"));
        if let Some(li) = base_item {
            found.push(supertype("extends", li));
        }
    }
    for panel in all(root, "section.tsd-panel") {
        let relation = match one(panel, "h4").map(|e| Source::Text.read(e)).as_deref() {
            Some("Extends") => "extends",
            Some("Implements") => "implements",
            _ => continue,
        };
        for li in all(panel, "ul.tsd-hierarchy > li") {
            found.push(supertype(relation, li));
        }
    }
    let mut out: Vec<serde_json::Value> = vec![];
    for s in found {
        let same = |o: &serde_json::Value| o["relation"] == s["relation"] && o["text"] == s["text"];
        if !out.iter().any(same) {
            out.push(s);
        }
    }
    out
}
