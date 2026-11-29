//! Splits a rendered signature into its top-level parts, respecting brackets and quotes.

/// Byte offsets of the characters of `s` that sit outside brackets and string literals.
pub(super) fn top_starts(s: &str) -> Vec<usize> {
    let mut out = vec![];
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (i, c) in s.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        if depth == 0 {
            out.push(i);
        }
        match c {
            '\'' | '"' => quote = Some(c),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
    }
    out
}
pub(super) fn find_top(s: &str, pat: &str) -> Option<usize> {
    top_starts(s).into_iter().find(|&i| s[i..].starts_with(pat))
}
pub(super) fn split_top_commas(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut start = 0;
    for i in top_starts(s) {
        if s[i..].starts_with(',') {
            out.push(&s[start..i]);
            start = i + 1;
        }
    }
    out.push(&s[start..]);
    out
}
/// Offset of the bracket that closes the one at `open`.
pub(super) fn matching_close(s: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (i, c) in s[open..].char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '\'' | '"' => quote = Some(c),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + i);
                }
            }
            _ => {}
        }
    }
    None
}
