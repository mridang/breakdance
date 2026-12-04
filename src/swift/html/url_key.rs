//! The key of a DocC URL: the lowercase path below `documentation/`, which stands in for the page.

/// The key of a DocC page or link, percent-decoded and lowercase.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct UrlKey(String);

impl UrlKey {
    /// The key of a URL or href, or `None` when it does not point below `documentation/`.
    pub(super) fn parse(url: &str) -> Option<Self> {
        let (_, tail) = url.split_once("/documentation/")?;
        let tail = tail.split(['?', '#']).next().unwrap_or(tail);
        Some(Self(Self::decode(tail.trim_matches('/')).to_lowercase()))
    }

    /// The key as text.
    pub(super) fn as_str(&self) -> &str {
        &self.0
    }

    /// Decodes `%XX` escapes. A malformed escape is kept as written.
    fn decode(s: &str) -> String {
        let b = s.as_bytes();
        let mut out = Vec::with_capacity(b.len());
        let mut i = 0;
        while i < b.len() {
            let hex = (b[i] == b'%' && i + 2 < b.len())
                .then(|| std::str::from_utf8(&b[i + 1..i + 3]).ok())
                .flatten()
                .and_then(|h| u8::from_str_radix(h, 16).ok());
            match hex {
                Some(v) => {
                    out.push(v);
                    i += 3;
                }
                None => {
                    out.push(b[i]);
                    i += 1;
                }
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    }
}
