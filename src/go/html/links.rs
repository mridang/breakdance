//! Links on a page, resolved to the qualified names of the symbols they point at, so that type
//! references can be linked to their symbols.

use std::collections::BTreeMap;

/// The link texts of one object, each mapped to the qualified name it points at.
#[derive(Default)]
pub struct Links(BTreeMap<String, String>);

impl Links {
    pub fn new() -> Self {
        Self::default()
    }

    /// The qualified name a link text resolves to, if the text was seen as a link.
    pub fn get(&self, text: &str) -> Option<&String> {
        self.0.get(text)
    }

    /// Records that the link text points at the qualified name, replacing any earlier record.
    pub fn insert(&mut self, text: String, qualified: String) {
        self.0.insert(text, qualified);
    }

    /// The qualified name an `href` points at, relative to the package `own`, or none when the
    /// href names a fragment that is not a symbol.
    pub fn target(href: &str, own: &str) -> Option<String> {
        let href = href
            .strip_prefix("https://pkg.go.dev")
            .or_else(|| href.strip_prefix("http://pkg.go.dev"))
            .unwrap_or(href);
        let (path, frag) = href.split_once('#')?;
        if frag.is_empty() || frag.contains('.') {
            return None;
        }
        let path = Self::drop_version(path.trim_start_matches('/'));
        let path = if path.is_empty() { own } else { path.as_str() };
        if path == "builtin" {
            return Some(frag.to_string());
        }
        Some(format!("{path}.{frag}"))
    }

    /// The path with every `@version` suffix removed from its segments.
    fn drop_version(path: &str) -> String {
        path.split('/')
            .map(|seg| seg.split('@').next().unwrap_or(seg))
            .collect::<Vec<_>>()
            .join("/")
    }
}
