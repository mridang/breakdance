//! Splits a signature text at its top level: at a separator, or at the colon of `name: Type`.

use super::text::Text;

impl Text<'_> {
    /// Splits at `sep` where no bracket is open; the trimmed, non-empty pieces.
    pub(crate) fn split_top(&self, sep: char) -> Vec<String> {
        let mut out = vec![];
        let mut depth = 0i32;
        let mut cur = String::new();
        let mut prev = ' ';
        for c in self.0.chars() {
            match c {
                '(' | '[' | '<' => depth += 1,
                ')' | ']' => depth -= 1,
                '>' if prev != '-' => depth -= 1,
                _ => {}
            }
            if c == sep && depth == 0 {
                out.push(cur.trim().to_string());
                cur.clear();
            } else {
                cur.push(c);
            }
            prev = c;
        }
        out.push(cur.trim().to_string());
        out.retain(|x| !x.is_empty());
        out
    }

    /// `pat: Type` split at the first single colon that no bracket encloses.
    pub(crate) fn split_colon(&self) -> Option<(String, String)> {
        let b = self.0.as_bytes();
        let mut depth = 0i32;
        for i in 0..b.len() {
            match b[i] {
                b'(' | b'[' | b'<' => depth += 1,
                b')' | b']' => depth -= 1,
                b'>' if i == 0 || b[i - 1] != b'-' => depth -= 1,
                b':' if depth == 0
                    && b.get(i + 1) != Some(&b':')
                    && (i == 0 || b[i - 1] != b':') =>
                {
                    let (l, r) = (&self.0[..i], &self.0[i + 1..]);
                    return Some((l.trim().to_string(), r.trim().to_string()));
                }
                _ => {}
            }
        }
        None
    }
}
