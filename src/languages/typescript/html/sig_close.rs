//! Finds the bracket that closes another in signature text, never counting inside a literal.

/// The closing bracket of an opening one in signature text.
pub(crate) struct SigClose;

impl SigClose {
    /// The byte offset of the bracket that closes the one at `open`, when one does.
    pub(crate) fn of(text: &str, open: usize) -> Option<usize> {
        let b = text.as_bytes();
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
}
