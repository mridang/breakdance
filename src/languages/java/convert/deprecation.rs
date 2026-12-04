//! Deprecation read from the `@Deprecated` annotation and the `@deprecated` doc tag.

use crate::model::Deprecation;

pub(crate) fn doc_tag(doc: &str, tag: &str) -> Option<String> {
    let mut out: Option<String> = None;
    for line in doc.lines() {
        let l = line.trim();
        match (&mut out, l.strip_prefix(tag)) {
            (None, Some(rest)) => out = Some(rest.trim().to_string()),
            (Some(_), _) if l.starts_with('@') => break,
            (Some(s), _) if !l.is_empty() => {
                s.push(' ');
                s.push_str(l);
            }
            _ => {}
        }
    }
    out
}

pub(crate) fn annotation_arg(anno: &str, key: &str) -> Option<String> {
    let i = anno.find(&format!("{key}="))? + key.len() + 1;
    let rest = &anno[i..];
    let end = rest.find([',', ')']).unwrap_or(rest.len());
    Some(rest[..end].trim().trim_matches('"').to_string())
}

pub(crate) fn deprecation(
    flag: bool,
    annos: &[String],
    doc: &Option<String>,
) -> Option<Deprecation> {
    let anno = annos
        .iter()
        .find(|a| a.starts_with("@java.lang.Deprecated"));
    if !flag && anno.is_none() {
        return None;
    }
    Some(Deprecation {
        message: doc
            .as_deref()
            .and_then(|d| doc_tag(d, "@deprecated"))
            .filter(|s| !s.is_empty()),
        since: anno.and_then(|a| annotation_arg(a, "since")),
        for_removal: anno
            .and_then(|a| annotation_arg(a, "forRemoval"))
            .is_some_and(|v| v == "true"),
    })
}
