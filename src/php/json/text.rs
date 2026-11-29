//! Text helpers for the BetterReflection reader: whitespace, splitting of type lists and the leading
//! type token.

/// Collapses every run of whitespace in a string to one space.
pub(crate) fn norm_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Split on `sep` at nesting depth 0 (`<>`, `()`, `{}`, `[]`).
pub(crate) fn split_top(s: &str, sep: char) -> Vec<String> {
    let mut out = vec![];
    let mut depth = 0i32;
    let mut cur = String::new();
    for ch in s.chars() {
        match ch {
            '<' | '(' | '{' | '[' => depth += 1,
            '>' | ')' | '}' | ']' => depth -= 1,
            _ => {}
        }
        if ch == sep && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    out.push(cur.trim().to_string());
    out
}

/// Take a leading type token (balanced brackets) and the remainder.
pub(crate) fn take_type(body: &str) -> (String, String) {
    let mut depth = 0i32;
    let mut end = body.len();
    for (i, ch) in body.char_indices() {
        match ch {
            '<' | '(' | '{' | '[' => depth += 1,
            '>' | ')' | '}' | ']' => depth -= 1,
            c if c.is_whitespace() && depth == 0 => {
                end = i;
                break;
            }
            _ => {}
        }
    }
    (body[..end].to_string(), body[end..].trim().to_string())
}
