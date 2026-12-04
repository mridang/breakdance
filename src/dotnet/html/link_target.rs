//! The uid a cross-reference link points at, read from its href and its displayed text.

const LEARN: &str = "https://learn.microsoft.com/dotnet/api/";

/// One link: where its href points and the text it displays.
pub(crate) struct LinkTarget<'a> {
    href: &'a str,
    text: &'a str,
}

impl<'a> LinkTarget<'a> {
    pub(crate) fn new(href: &'a str, text: &'a str) -> Self {
        Self { href, text }
    }

    /// The uid of the link target. Pages in the same folder are named after the uid (generic
    /// arity `` ` `` becomes `-`), so they are exact. Microsoft Learn links are lower case, so
    /// the namespace segments are capitalized and the last segment takes the link text's case.
    pub(crate) fn uid(&self) -> Option<String> {
        let href = self.href.split('#').next().unwrap_or("");
        if let Some(path) = href.strip_prefix(LEARN) {
            return self.learn_uid(path);
        }
        if href.contains("://") {
            return None;
        }
        let stem = href.strip_suffix(".html")?;
        let (stem, arity) = split_arity(stem);
        Some(format!("{stem}{arity}"))
    }

    fn learn_uid(&self, path: &str) -> Option<String> {
        let (stem, arity) = split_arity(path);
        let segs: Vec<&str> = stem.split('.').collect();
        let last = segs.last()?;
        let last = if last.eq_ignore_ascii_case(self.text) {
            self.text.to_string()
        } else {
            capitalize(last)
        };
        let mut parts: Vec<String> = segs[..segs.len() - 1]
            .iter()
            .map(|s| capitalize(s))
            .collect();
        parts.push(format!("{last}{arity}"));
        Some(parts.join("."))
    }
}

/// `Name-2` becomes `Name` with arity `` `2 ``.
fn split_arity(s: &str) -> (&str, String) {
    if let Some((base, n)) = s.rsplit_once('-')
        && !n.is_empty()
        && n.chars().all(|c| c.is_ascii_digit())
    {
        return (base, format!("`{n}"));
    }
    (s, String::new())
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}
