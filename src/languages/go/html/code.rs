//! The scans the declaration parsers share: the bracket that closes another, the first space that
//! sits outside brackets, and the identifier a text starts with.

/// A slice of declaration text, read with the scans below.
pub struct Code<'a>(pub &'a str);

impl<'a> Code<'a> {
    /// The byte offset of the `close` that brings the nesting of `open` back to zero, or none when
    /// it never does.
    pub fn matching(&self, open: char, close: char) -> Option<usize> {
        let mut depth = 0i32;
        for (i, c) in self.0.char_indices() {
            if c == open {
                depth += 1;
            } else if c == close {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
        }
        None
    }

    /// The byte offset of the first whitespace that sits outside every bracket.
    pub fn top_space(&self) -> Option<usize> {
        let mut depth = 0i32;
        for (i, c) in self.0.char_indices() {
            match c {
                '[' | '(' | '{' => depth += 1,
                ']' | ')' | '}' => depth -= 1,
                c if c.is_whitespace() && depth == 0 => return Some(i),
                _ => {}
            }
        }
        None
    }

    /// Reports whether the whole text is one identifier, which is not empty and not a number.
    pub fn is_ident(&self) -> bool {
        let s = self.0;
        !s.is_empty()
            && !s.starts_with(|c: char| c.is_ascii_digit())
            && s.chars().all(|c| c.is_alphanumeric() || c == '_')
    }

    /// The identifier the text starts with, empty when it starts with anything else.
    pub fn ident_prefix(&self) -> &'a str {
        let s = self.0;
        let end = s
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(s.len());
        &s[..end]
    }
}
