//! Splitting javadoc signature text at top-level separators and reading annotation spans.

/// Splits at `sep` outside `<>`, `()`, `[]`, `{}` and string literals; empty parts are dropped.
pub(crate) fn split_outside(s: &str, sep: char) -> Vec<String> {
    let (mut depth, mut quoted, mut start, mut out) = (0i32, false, 0usize, Vec::new());
    for (i, c) in s.char_indices() {
        match c {
            '"' => quoted = !quoted,
            _ if quoted => {}
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => depth -= 1,
            c if c == sep && depth == 0 => {
                out.push(s[start..i].trim().to_string());
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(s[start..].trim().to_string());
    out.retain(|p| !p.is_empty());
    out
}

/// The end (exclusive) of the annotation that starts `s`, with its argument list if any.
pub(crate) fn annotation_end(s: &str) -> usize {
    let b = s.as_bytes();
    let mut i = 1;
    while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'.' | b'_' | b'$')) {
        i += 1;
    }
    if i < b.len() && b[i] == b'(' {
        let (mut depth, mut quoted) = (0i32, false);
        while i < b.len() {
            let c = b[i];
            if quoted {
                if c == b'\\' {
                    i += 1;
                } else if c == b'"' {
                    quoted = false;
                }
            } else if c == b'"' {
                quoted = true;
            } else if c == b'(' {
                depth += 1;
            } else if c == b')' {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            i += 1;
        }
    }
    i.min(s.len())
}

pub(crate) fn split_annotations(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = s.trim();
    while rest.starts_with('@') {
        let end = annotation_end(rest);
        out.push(rest[..end].to_string());
        rest = rest[end..].trim_start();
    }
    out
}

/// The text between a `(` and its matching `)`, for a string that starts with `(`.
pub(crate) fn balanced(s: &str) -> Option<&str> {
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&s[1..i]);
                }
            }
            _ => {}
        }
    }
    None
}
