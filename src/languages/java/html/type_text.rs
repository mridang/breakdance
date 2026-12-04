//! Type text as the JSON dump writes it, and the top-level splitting of comma and ampersand lists.

use crate::base::html::collapse_whitespace;

/// Text of types and of the lists of types a signature prints.
pub(crate) struct TypeText;

impl TypeText {
    /// A type as the dump writes it: spaces are collapsed and spaces after commas inside `<...>`
    /// are dropped.
    pub(crate) fn normalize(text: &str) -> String {
        collapse_whitespace(text).replace(", ", ",")
    }

    /// Splits at `sep` outside `<>`, `()`, `[]`, `{}` and string literals. Trimmed, and empty
    /// parts are dropped.
    pub(crate) fn split_outside(text: &str, sep: char) -> Vec<String> {
        let (mut depth, mut quoted, mut start, mut out) = (0i32, false, 0usize, Vec::new());
        for (i, c) in text.char_indices() {
            match c {
                '"' => quoted = !quoted,
                _ if quoted => {}
                '<' | '(' | '[' | '{' => depth += 1,
                '>' | ')' | ']' | '}' => depth -= 1,
                c if c == sep && depth == 0 => {
                    out.push(text[start..i].trim().to_string());
                    start = i + c.len_utf8();
                }
                _ => {}
            }
        }
        out.push(text[start..].trim().to_string());
        out.retain(|p| !p.is_empty());
        out
    }
}
