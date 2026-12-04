//! A rendered Rust signature as text, scanned at its top level: round, square and angle brackets
//! count, and a `>` that is the head of `->` closes nothing.

/// A signature text that can be split and matched by its brackets.
pub(crate) struct Text<'s>(pub(crate) &'s str);

impl Text<'_> {
    /// Index of the bracket that closes the one at `open`.
    pub(crate) fn matching(&self, open: usize) -> Option<usize> {
        let b = self.0.as_bytes();
        let mut depth = 0i32;
        for (i, &c) in b.iter().enumerate().skip(open) {
            match c {
                b'(' | b'[' | b'<' => depth += 1,
                b')' | b']' => depth -= 1,
                b'>' if i == 0 || b[i - 1] != b'-' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return Some(i);
            }
        }
        None
    }

    /// Byte index of `pat` where no bracket is open.
    pub(crate) fn find_top(&self, pat: &str) -> Option<usize> {
        let b = self.0.as_bytes();
        let mut depth = 0i32;
        for i in 0..b.len() {
            match b[i] {
                b'(' | b'[' | b'<' => depth += 1,
                b')' | b']' => depth -= 1,
                b'>' if i == 0 || b[i - 1] != b'-' => depth -= 1,
                _ => {}
            }
            if depth == 0 && self.0[i..].starts_with(pat) {
                return Some(i);
            }
        }
        None
    }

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

    /// The leading identifier.
    pub(crate) fn ident(&self) -> String {
        self.0
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect()
    }

    /// The leading path (`a::b::C`).
    pub(crate) fn ident_path(&self) -> String {
        self.0
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
            .collect()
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

#[cfg(test)]
#[path = "text.test.rs"]
mod tests;
