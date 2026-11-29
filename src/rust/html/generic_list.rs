//! Rustdoc HTML conversion of generic_list, leading_generics, impl_header.

use super::*;

pub(crate) fn generic_list(inner: &str) -> Vec<Generic> {
    split_top(inner, ',')
        .iter()
        .map(|p| {
            if let Some(rest) = p.strip_prefix("const ") {
                let (name, ty) =
                    split_colon(rest).unwrap_or_else(|| (rest.trim().to_string(), String::new()));
                let ty = ty.split(" = ").next().unwrap_or("").to_string();
                Generic {
                    name,
                    bounds: vec![],
                    default: None,
                    konst: Some(ty),
                }
            } else if p.starts_with('\'') {
                let name = p
                    .split(|c: char| c == ':' || c.is_whitespace())
                    .next()
                    .unwrap_or("")
                    .to_string();
                Generic {
                    name,
                    bounds: vec![],
                    default: None,
                    konst: None,
                }
            } else {
                let (head, default) = match find_top(p, " = ") {
                    Some(i) => (p[..i].to_string(), Some(p[i + 3..].trim().to_string())),
                    None => (p.clone(), None),
                };
                let (name, bounds) = match split_colon(&head) {
                    Some((n, b)) => (n, split_top(&b, '+')),
                    None => (head.trim().to_string(), vec![]),
                };
                Generic {
                    name,
                    bounds,
                    default,
                    konst: None,
                }
            }
        })
        .collect()
}

/// The `<...>` after an item name, and what follows it.
pub(crate) fn leading_generics(s: &str) -> (Vec<Generic>, &str) {
    let s = s.trim_start();
    if !s.starts_with('<') {
        return (vec![], s);
    }
    match matching(s, 0) {
        Some(close) => (generic_list(&s[1..close]), &s[close + 1..]),
        None => (vec![], s),
    }
}

/// `(for, generics, where)` of an impl header: `impl<T> Clone for Pt<T>` gives the generics
/// `T` and the rest `Clone for Pt<T>`.
pub(crate) fn impl_header(t: &str) -> (String, String) {
    let s = t
        .trim()
        .strip_prefix("impl")
        .unwrap_or(t.trim())
        .trim_start();
    if s.starts_with('<')
        && let Some(close) = matching(s, 0)
    {
        return (s[1..close].to_string(), s[close + 1..].trim().to_string());
    }
    (String::new(), s.to_string())
}
