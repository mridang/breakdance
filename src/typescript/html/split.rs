//! Splits signature text at top-level separators, finding matching brackets.

/// For each byte of `s`: true when it sits outside brackets and quotes. `=>` is not a bracket.
pub(crate) fn top_level(s: &str) -> Vec<bool> {
    let b = s.as_bytes();
    let mut top = vec![false; b.len()];
    let (mut depth, mut quote, mut i) = (0i32, None::<u8>, 0usize);
    while i < b.len() {
        let c = b[i];
        if let Some(q) = quote {
            if c == b'\\' {
                i += 2;
                continue;
            }
            if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        top[i] = depth == 0;
        match c {
            b'"' | b'\'' | b'`' => quote = Some(c),
            b'(' | b'[' | b'{' | b'<' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b'>' if i == 0 || b[i - 1] != b'=' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    top
}

pub(crate) fn split_top(s: &str, sep: u8) -> Vec<&str> {
    let top = top_level(s);
    let b = s.as_bytes();
    let mut parts = vec![];
    let mut start = 0;
    for i in 0..b.len() {
        if top[i] && b[i] == sep {
            parts.push(&s[start..i]);
            start = i + 1;
        }
    }
    parts.push(&s[start..]);
    parts
}

pub(crate) fn find_top(s: &str, pat: &str) -> Option<usize> {
    let top = top_level(s);
    let b = s.as_bytes();
    (0..b.len()).find(|&i| top[i] && b[i..].starts_with(pat.as_bytes()))
}

/// Index of the bracket that closes the one at `open`.
pub(crate) fn close_of(s: &str, open: usize) -> Option<usize> {
    let b = s.as_bytes();
    let (mut depth, mut quote, mut i) = (0i32, None::<u8>, open);
    while i < b.len() {
        let c = b[i];
        if let Some(q) = quote {
            if c == b'\\' {
                i += 2;
                continue;
            }
            if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match c {
            b'"' | b'\'' | b'`' => quote = Some(c),
            b'(' | b'[' | b'{' | b'<' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            b'>' if i == 0 || b[i - 1] != b'=' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}
