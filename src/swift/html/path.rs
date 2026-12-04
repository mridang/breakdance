//! The dotted path of a page and the components it is made of.

use super::sig::SwiftSig;
use crate::base::html::Entry;

/// The components of the entry's path: the module, its containers, then the name. The name may
/// itself hold dots (an operator), so it is taken from the entry and not split from the path.
pub(super) fn components(e: &Entry<SwiftSig>) -> Vec<String> {
    let prefix = e.path.strip_suffix(e.name.as_str()).unwrap_or_default();
    let mut parts: Vec<String> = prefix
        .trim_end_matches('.')
        .split('.')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect();
    parts.push(e.name.clone());
    parts
}

/// The `/`-separated key of an entry, which stands in for a USR.
pub(super) fn key(e: &Entry<SwiftSig>) -> String {
    components(e).join("/")
}

#[cfg(test)]
#[path = "path.test.rs"]
mod tests;
