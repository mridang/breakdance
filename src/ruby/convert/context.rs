//! The type context of one conversion: the known type ids and the package root that type names are
//! resolved against.

use std::collections::BTreeSet;

/// The ids and root that type names are resolved against.
pub(crate) struct Ctx {
    pub(crate) known: BTreeSet<String>,
    pub(crate) root: Option<String>,
}

impl Ctx {
    /// The known id a name refers to from the scope `scope`, searching the enclosing namespaces
    /// from the innermost outwards. A name with a leading `::` is absolute.
    pub(crate) fn resolve(&self, name: &str, scope: &str) -> Option<String> {
        let n = name.trim();
        if let Some(abs) = n.strip_prefix("::") {
            return self.known.contains(abs).then(|| abs.to_string());
        }
        let mut sc = scope;
        loop {
            let cand = if sc.is_empty() {
                n.to_string()
            } else {
                format!("{sc}::{n}")
            };
            if self.known.contains(&cand) {
                return Some(cand);
            }
            if sc.is_empty() {
                return None;
            }
            sc = sc.rfind("::").map_or("", |i| &sc[..i]);
        }
    }
}
