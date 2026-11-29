//! Symbol classification: whether a symbol is internal, and which symbols carry a public-API mark.

use crate::check::policy::{InternalRules, Policy};
use crate::model::{Snapshot, Symbol};
use std::collections::HashMap;

pub(super) fn is_internal(s: &Symbol, rules: &InternalRules) -> bool {
    s.internal
        || rules.id_markers.iter().any(|m| s.id.contains(m.as_str()))
        || has_marker(s, &rules.text_markers)
}

/// A marker counts when an annotation contains it or a docs line starts with it, so prose that
/// merely mentions a tag ("leaks an @internal type") does not hide the symbol.
fn has_marker(s: &Symbol, markers: &[String]) -> bool {
    markers.iter().any(|m| {
        s.annotations.iter().any(|a| a.contains(m.as_str()))
            || s.docs.as_deref().is_some_and(|d| {
                d.lines().any(|l| {
                    l.trim()
                        .trim_start_matches(['*', '/', '#', '!', ' '])
                        .starts_with(m.as_str())
                })
            })
    })
}

/// Per symbol (snapshot order): does it or an ancestor carry a public_api_marker?
pub(super) fn marked_flags(snapshot: &Snapshot, policy: &Policy) -> Vec<bool> {
    let markers = policy.public_api_markers();
    let own: HashMap<&str, bool> = snapshot
        .symbols
        .iter()
        .map(|s| (s.id.as_str(), has_marker(s, markers)))
        .collect();
    let parent: HashMap<&str, &str> = snapshot
        .symbols
        .iter()
        .filter_map(|s| s.parent.as_deref().map(|p| (s.id.as_str(), p)))
        .collect();
    snapshot
        .symbols
        .iter()
        .map(|s| {
            let mut cur = Some(s.id.as_str());
            let mut hops = 0;
            while let Some(id) = cur {
                if own.get(id).copied().unwrap_or(false) {
                    return true;
                }
                hops += 1;
                cur = parent.get(id).copied().filter(|_| hops < 64);
            }
            false
        })
        .collect()
}
