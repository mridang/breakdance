//! Rustdoc HTML conversion of ident_path, generic_args.

use super::*;

/// The leading path (`a::b::C`) of a type.
pub(crate) fn ident_path(s: &str) -> String {
    s.chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
        .collect()
}

/// Generic arguments of a type (`Option<Box<T>>` gives `Box<T>`), lifetimes dropped. A tuple
/// gives its elements and an array its element type.
pub(crate) fn generic_args(t: &str) -> Vec<String> {
    let s = strip_qualifiers(t);
    let (open, parts_of_array) = if s.starts_with('(') {
        (0, false)
    } else if s.starts_with('[') {
        (0, true)
    } else {
        let n = ident_path(s).len();
        if !s[n..].starts_with('<') {
            return vec![];
        }
        (n, false)
    };
    let Some(close) = matching(s, open) else {
        return vec![];
    };
    let inner = &s[open + 1..close];
    let parts = if parts_of_array {
        split_top(inner, ';').into_iter().take(1).collect()
    } else {
        split_top(inner, ',')
    };
    parts.into_iter().filter(|p| !p.starts_with('\'')).collect()
}
