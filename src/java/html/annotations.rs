//! Annotation spans at the front of a signature text, such as `@Deprecated(since = "9")`.

/// The annotations a signature text starts with.
pub(crate) struct Annotations;

impl Annotations {
    /// Takes the annotations at the front of the text, and returns them with the rest of the text.
    pub(crate) fn take(text: &str) -> (Vec<String>, &str) {
        let mut out = Vec::new();
        let mut rest = text;
        while rest.starts_with('@') {
            let end = Self::end(rest);
            out.push(rest[..end].to_string());
            rest = rest[end..].trim_start();
        }
        (out, rest)
    }

    /// The end (exclusive) of the annotation that starts `text`, with its argument list if any.
    fn end(text: &str) -> usize {
        let b = text.as_bytes();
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
        i.min(text.len())
    }
}
