//! Splitting a type text on a separator that counts only at nesting depth 0, so `array<int|string>`
//! is one part and `int|string` is two.

/// A type text and the separator to split it on.
pub(crate) struct DepthSplit<'a> {
    text: &'a str,
    sep: char,
}

impl<'a> DepthSplit<'a> {
    pub(crate) fn new(text: &'a str, sep: char) -> Self {
        Self { text, sep }
    }

    /// The parts, each trimmed. Brackets `<>`, `()`, `{}` and `[]` raise the depth.
    pub(crate) fn parts(&self) -> Vec<String> {
        let mut out = vec![];
        let mut depth = 0i32;
        let mut cur = String::new();
        for ch in self.text.chars() {
            match ch {
                '<' | '(' | '{' | '[' => depth += 1,
                '>' | ')' | '}' | ']' => depth -= 1,
                _ => {}
            }
            if ch == self.sep && depth == 0 {
                out.push(cur.trim().to_string());
                cur.clear();
            } else {
                cur.push(ch);
            }
        }
        out.push(cur.trim().to_string());
        out
    }
}
