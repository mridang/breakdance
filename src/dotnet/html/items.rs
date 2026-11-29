//! Reads uid parameters, item parts and return text from HTML sections.

use crate::dotnet::text::brackets::skip_attrs;
use crate::dotnet::text::split::{split_args, top_level_eq};

/// Parameter uids of a member uid (`Ns.T.M(System.Int32,System.String)`); `None` when the
/// uid has no parameter list.
pub(crate) fn uid_params(uid: &str) -> Option<Vec<String>> {
    let open = uid.find('(')?;
    let close = uid.rfind(')')?;
    (close > open).then(|| split_args(&uid[open + 1..close]))
}

/// Modifier, displayed type and name of one parameter of a declaration.
pub(crate) fn item_parts(item: &str) -> (Option<String>, String, String) {
    let s = skip_attrs(item).trim();
    let mut s = top_level_eq(s).map_or(s, |e| s[..e].trim_end());
    let mut modifier = None;
    loop {
        let end = s.find(char::is_whitespace).unwrap_or(s.len());
        let tok = &s[..end];
        if !matches!(tok, "ref" | "out" | "in" | "params" | "this" | "scoped") {
            break;
        }
        modifier.get_or_insert_with(|| tok.to_string());
        s = s[end..].trim_start();
    }
    let (ty, name) = match s.rfind(char::is_whitespace) {
        Some(i) => (s[..i].trim(), s[i..].trim()),
        None => ("", s),
    };
    (
        modifier,
        ty.to_string(),
        name.trim_start_matches('@').to_string(),
    )
}

/// Displayed return type of a declaration (after its access and modifier keywords), or
/// `None` for constructors and for members without one.
pub(crate) fn return_text(rest: &str, kind: &str) -> Option<String> {
    let s = rest.trim();
    match kind {
        "constructor" => None,
        "operator" => {
            let i = s.find("operator ")?;
            let before = s[..i].trim();
            if before.is_empty() || before == "implicit" || before == "explicit" {
                let after = &s[i + "operator ".len()..];
                let end = after.find('(').unwrap_or(after.len());
                Some(after[..end].trim().to_string()).filter(|t| !t.is_empty())
            } else {
                Some(before.to_string())
            }
        }
        _ => {
            let s = s.strip_prefix("event ").unwrap_or(s);
            let end = s.find(['(', '{', ';', '=', '[']).unwrap_or(s.len());
            let head = s[..end].trim();
            let ty = if kind == "property" && s[end..].starts_with('[') {
                head.strip_suffix("this").unwrap_or(head).trim()
            } else {
                head.rfind(char::is_whitespace)
                    .map_or("", |i| head[..i].trim())
            };
            (!ty.is_empty()).then(|| ty.to_string())
        }
    }
}
