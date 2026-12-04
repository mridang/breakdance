//! Splits signature text at its top-level separators and finds the brackets that close each other.

/// Signature text scanned for brackets and string literals.
pub(crate) struct SigScan<'a>(&'a str);

impl<'a> SigScan<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Self(text)
    }

    /// For each byte of the text: true when it sits outside brackets and quotes. `=>` is not a
    /// bracket.
    fn top_level(&self) -> Vec<bool> {
        let b = self.0.as_bytes();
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

    /// The pieces of the text between its top-level occurrences of the byte `sep`.
    pub(crate) fn split(&self, sep: u8) -> Vec<&'a str> {
        let text = self.0;
        let top = self.top_level();
        let b = text.as_bytes();
        let mut parts = vec![];
        let mut start = 0;
        for i in 0..b.len() {
            if top[i] && b[i] == sep {
                parts.push(&text[start..i]);
                start = i + 1;
            }
        }
        parts.push(&text[start..]);
        parts
    }

    /// The byte offset of the first top-level occurrence of `pat`.
    pub(crate) fn find(&self, pat: &str) -> Option<usize> {
        let top = self.top_level();
        let b = self.0.as_bytes();
        (0..b.len()).find(|&i| top[i] && b[i..].starts_with(pat.as_bytes()))
    }
}
