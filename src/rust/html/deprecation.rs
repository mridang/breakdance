//! Reads a stability badge into a deprecation.

use super::node::{Node, Skip};
use crate::model::Deprecation;

/// The text of a stability badge: `Deprecated since 1.2.0: use x` or `Deprecated: x`.
pub(crate) struct Badge(pub(crate) String);

impl Badge {
    pub(crate) fn deprecation(&self) -> Deprecation {
        let non_empty = |s: &str| {
            let t = s.trim();
            (!t.is_empty()).then(|| t.to_string())
        };
        let rest = self.0.trim_start_matches("Deprecated").trim_start();
        let (since, message) = match rest.strip_prefix("since ") {
            Some(r) => match r.split_once(':') {
                Some((s, m)) => (Some(s.trim().to_string()), non_empty(m)),
                None => (Some(r.trim().to_string()), None),
            },
            None => (None, non_empty(rest.strip_prefix(':').unwrap_or(""))),
        };
        Deprecation {
            message,
            since,
            for_removal: false,
        }
    }
}

impl Node<'_> {
    /// The deprecation badge under this element, if it carries one.
    pub(crate) fn deprecated(self) -> Option<Deprecation> {
        self.first(".stab.deprecated")
            .map(|d| Badge(d.text(Skip::Nothing)).deprecation())
    }
}
