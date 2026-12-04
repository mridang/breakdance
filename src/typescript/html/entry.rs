//! Reads one signature entry of a member section into an entry record.

use super::*;

pub(crate) fn read_entry(scope: ElementRef, sig_el: ElementRef) -> SigEntry {
    let desc = first_child(scope, "div", Some("tsd-description")).unwrap_or(scope);
    let text = Source::Text.read(sig_el);
    let by_keyword = match text.split_once(' ').map(|(k, _)| k) {
        Some("get") => Some(K_GET.to_string()),
        Some("set") => Some(K_SET.to_string()),
        Some("new") => Some(K_CTOR.to_string()),
        _ => None,
    };
    SigEntry {
        kind: sig_kind(sig_el).or(by_keyword),
        sig: parse_sig(&text),
        doc: read_doc(&comment_blocks(desc), &tag_texts(desc)),
        location: first_child(desc, "aside", Some("tsd-sources")).and_then(location_of),
        relations: relation_notes(desc),
        defaults: param_defaults(desc),
    }
}

pub(crate) fn visibility_of(section: ElementRef, tags: &[String]) -> Visibility {
    if has_class(&section, "tsd-is-private") || tags.iter().any(|t| t == "Private") {
        Visibility::Private
    } else if has_class(&section, "tsd-is-protected") || tags.iter().any(|t| t == "Protected") {
        Visibility::Protected
    } else {
        Visibility::Public
    }
}

pub(crate) fn tag_modifiers(tags: &[String]) -> Vec<String> {
    [
        ("Static", "static"),
        ("Abstract", "abstract"),
        ("Readonly", "readonly"),
        ("Optional", "optional"),
    ]
    .iter()
    .filter(|(tag, _)| tags.iter().any(|t| t == tag))
    .map(|(_, m)| m.to_string())
    .collect()
}

pub(crate) fn parent_of(p: &HtmlPage) -> Option<String> {
    (!p.owner.is_empty()).then(|| p.owner.join("."))
}

/// Lines of the interface header block, split at `<br>`.
pub(crate) fn signature_lines(e: ElementRef) -> Vec<String> {
    let mut lines = vec![String::new()];
    for child in e.children() {
        let piece = match (child.value().as_text(), ElementRef::wrap(child)) {
            (Some(t), _) => t.to_string(),
            (None, Some(c)) if c.value().name() == "br" => {
                lines.push(String::new());
                continue;
            }
            (None, Some(c)) => c.text().collect::<String>(),
            (None, None) => continue,
        };
        if let Some(line) = lines.last_mut() {
            line.push_str(&piece);
        }
    }
    lines.iter().map(|l| collapse_whitespace(l)).collect()
}
