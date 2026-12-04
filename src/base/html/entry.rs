//! One documented object as a dialect reads it: its kind, path, labels, signature, docstring, bases
//! and members.

/// An object read from a page. `name` is the last segment of `path`; `members` are its children.
pub struct Entry<S> {
    /// Language-specific values the shared fields do not name, such as visibility or file and line.
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
    pub kind: &'static str,
    pub name: String,
    pub path: String,
    pub labels: Vec<String>,
    pub bases: Vec<String>,
    pub sig: S,
    pub docs: Option<String>,
    pub members: Vec<Entry<S>>,
}

impl<S> Entry<S> {
    /// An object with no docstring, bases or members, named by the last segment of its path.
    pub fn new(kind: &'static str, path: String, labels: Vec<String>, sig: S) -> Self {
        Self {
            extra: Default::default(),
            kind,
            name: last_segment(&path).to_string(),
            path,
            labels,
            bases: vec![],
            sig,
            docs: None,
            members: vec![],
        }
    }
}

/// The last dot-separated segment of a dotted path, or the whole path when it has no dot.
fn last_segment(path: &str) -> &str {
    path.rsplit('.').next().unwrap_or(path)
}

#[cfg(test)]
#[path = "entry.test.rs"]
mod tests;
