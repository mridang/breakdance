//! String helpers that normalise, split and match the Ruby type text and names the converter reads.

use crate::base::html::collapse_whitespace;

/// Collapses runs of whitespace into single spaces and trims both ends.
pub(crate) fn norm(s: &str) -> String {
    collapse_whitespace(s)
}

/// Index of the bracket closing the one at byte `start`.
pub(crate) fn matching(s: &str, start: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in s.char_indices().skip_while(|(i, _)| *i < start) {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Split on `sep` at bracket depth zero.
pub(crate) fn split_top(s: &str, sep: char) -> Vec<String> {
    let mut out = vec![];
    let mut depth = 0i32;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if c == sep && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// Removes surrounding whitespace and a leading `::` from a constant path.
pub(crate) fn strip_abs(s: &str) -> &str {
    s.trim().trim_start_matches("::")
}

/// True when the text looks like a Ruby method or variable name.
pub(crate) fn is_ident(s: &str) -> bool {
    let mut cs = s.chars();
    matches!(cs.next(), Some(c) if c.is_ascii_lowercase() || c == '_')
        && cs.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '?' || c == '!')
}

/// Splits `Type name` into its parts; the name is the last top-level word when it looks like one.
pub(crate) fn split_name(t: &str) -> (String, Option<String>) {
    let mut depth = 0i32;
    let mut last = None;
    for (i, c) in t.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            c if c.is_whitespace() && depth == 0 => last = Some(i),
            _ => {}
        }
    }
    if let Some(i) = last {
        let before = t[..i].trim();
        let cand = t[i..].trim();
        if !before.is_empty()
            && is_ident(cand)
            && !before.ends_with('|')
            && !before.ends_with('&')
            && !before.ends_with("->")
        {
            return (before.to_string(), Some(cand.to_string()));
        }
    }
    (t.trim().to_string(), None)
}
