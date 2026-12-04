//! Text helpers for declarations: whitespace normalisation and bracket-aware searches.

use crate::languages::swift::dump::Frag;

/// The spelling of every fragment, joined into the declaration text.
pub(crate) fn frag_text(f: &[Frag]) -> String {
    f.iter().map(|x| x.spelling.as_str()).collect()
}

/// Collapses every run of whitespace into one space and trims the ends.
pub(crate) fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The change in bracket depth that a character causes. A `>` right after `-` is an arrow, not a
/// closing bracket.
pub(crate) fn delta(prev: Option<char>, c: char) -> i32 {
    match c {
        '(' | '[' | '{' | '<' => 1,
        ')' | ']' | '}' => -1,
        '>' if prev != Some('-') => -1,
        _ => 0,
    }
}

/// The byte index of the first occurrence of `pat` that is outside every bracket.
pub(crate) fn find_top(s: &str, pat: &str) -> Option<usize> {
    let mut depth = 0;
    let mut prev = None;
    for (i, c) in s.char_indices() {
        if depth == 0 && s[i..].starts_with(pat) {
            return Some(i);
        }
        depth += delta(prev, c);
        prev = Some(c);
    }
    None
}

/// Splits on `sep` where it is outside every bracket, trimming each piece. The last piece is kept
/// when it is non-empty or follows a separator, so empty text gives no pieces.
pub(crate) fn split_top(s: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let (mut depth, mut start, mut prev) = (0, 0, None);
    for (i, c) in s.char_indices() {
        if depth == 0 && c == sep {
            out.push(s[start..i].trim().to_string());
            start = i + c.len_utf8();
        }
        depth += delta(prev, c);
        prev = Some(c);
    }
    let last = s[start..].trim();
    if !last.is_empty() || !out.is_empty() {
        out.push(last.to_string());
    }
    out
}
