//! Skips attribute lines and finds matching brackets in C# text.

/// Skips leading `[...]` attribute groups.
pub(crate) fn skip_attrs(mut s: &str) -> &str {
    loop {
        s = s.trim_start();
        if !s.starts_with('[') {
            return s;
        }
        match close_index(s, '[', ']') {
            Some(e) => s = &s[e..],
            None => return s,
        }
    }
}

/// Byte index just past the `close` that matches the `open` at the start of `s`, skipping
/// string literals.
pub(crate) fn close_index(s: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    for (i, c) in s.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        if c == '"' {
            in_str = true;
        } else if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Some(i + c.len_utf8());
            }
        }
    }
    None
}
