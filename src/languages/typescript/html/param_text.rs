//! One parameter as a signature's text prints it: `name?: T`, `...rest: T[]`.

use super::sig_scan::SigScan;
use crate::base::html::collapse_whitespace;

/// A parameter read from signature text: its name, rest and optional markers, and its type text.
#[derive(Clone)]
pub(crate) struct ParamText {
    pub(crate) name: String,
    pub(crate) rest: bool,
    pub(crate) optional: bool,
    pub(crate) ty: Option<String>,
}

impl ParamText {
    /// Parses the text between a signature's parentheses into its parameters.
    pub(crate) fn parse_list(text: &str) -> Vec<Self> {
        SigScan::new(text)
            .split(b',')
            .into_iter()
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(Self::parse)
            .collect()
    }

    fn parse(text: &str) -> Self {
        let (rest, p) = match text.strip_prefix("...") {
            Some(r) => (true, r),
            None => (false, text),
        };
        let end = p.find([':', '?']).unwrap_or(p.len());
        let after = &p[end..];
        let (optional, after) = match after.strip_prefix('?') {
            Some(r) => (true, r),
            None => (false, after),
        };
        Self {
            name: p[..end].trim().to_string(),
            rest,
            optional,
            ty: after.strip_prefix(':').map(collapse_whitespace),
        }
    }
}
