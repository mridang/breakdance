//! Reads extends, implements and parameter default relations from TypeDoc HTML descriptions.

use super::*;

/// `Inherited from`, `Overrides` and `Implementation of` notes of a member.
pub(crate) fn relation_notes(desc: ElementRef) -> Vec<(&'static str, String)> {
    let Some(aside) = first_child(desc, "aside", Some("tsd-sources")) else {
        return vec![];
    };
    children(aside, "p")
        .into_iter()
        .filter_map(|p| {
            let t = Source::Text.read(p);
            [
                ("Inherited from ", "inherited_from"),
                ("Overrides ", "overwrites"),
                ("Implementation of ", "implementation_of"),
            ]
            .into_iter()
            .find_map(|(pre, key)| {
                t.strip_prefix(pre)
                    .map(|r| (key, r.trim_end_matches('.').to_string()))
            })
        })
        .collect()
}

/// `name = value` defaults from a signature's parameter list.
pub(crate) fn param_defaults(desc: ElementRef) -> Vec<(String, String)> {
    let Some(list) = first_child(desc, "div", Some("tsd-parameters"))
        .and_then(|d| first_child(d, "ul", Some("tsd-parameter-list")))
    else {
        return vec![];
    };
    children(list, "li")
        .into_iter()
        .filter_map(|li| {
            let name = one(li, "span.tsd-kind-parameter").map(|e| Source::Text.read(e))?;
            let text = Source::Text.read(li);
            let (_, default) = text.split_once(" = ")?;
            Some((name, default.trim().to_string()))
        })
        .collect()
}

/// The `tsd-kind-*` class of the signature's name, e.g. `tsd-kind-property`.
pub(crate) fn sig_kind(sig: ElementRef) -> Option<String> {
    all(sig, "span")
        .into_iter()
        .flat_map(|s| s.value().classes().map(str::to_string).collect::<Vec<_>>())
        .find(|c| {
            c.starts_with("tsd-kind-")
                && c != "tsd-kind-parameter"
                && c != "tsd-kind-type-parameter"
        })
}

/// Signature divs of a member section with the element that holds their description.
pub(crate) fn signature_slots(section: ElementRef) -> Vec<(ElementRef, ElementRef)> {
    match first_child(section, "ul", Some("tsd-signatures")) {
        Some(ul) => children(ul, "li")
            .into_iter()
            .filter_map(|li| first_child(li, "div", Some("tsd-signature")).map(|sig| (li, sig)))
            .collect(),
        None => first_child(section, "div", Some("tsd-signature"))
            .map(|sig| (section, sig))
            .into_iter()
            .collect(),
    }
}
