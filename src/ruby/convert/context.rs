//! The type context of one conversion: the known type ids, the package root and each type's type
//! parameters.

use std::collections::{BTreeMap, BTreeSet};

/// The ids, root and declared type parameters that type names are resolved against.
pub(crate) struct Ctx {
    pub(crate) known: BTreeSet<String>,
    pub(crate) root: Option<String>,
    /// Declared type parameter names per type id (`class Box[T]` gives `Box` -> `T`).
    pub(crate) class_tparams: BTreeMap<String, Vec<String>>,
}

impl Ctx {
    /// Type parameters in scope at `scope`: its own and those of every enclosing namespace.
    pub(crate) fn class_tvars(&self, scope: &str) -> Vec<String> {
        let mut out = vec![];
        let mut sc = scope;
        loop {
            if let Some(v) = self.class_tparams.get(sc) {
                out.extend(v.iter().cloned());
            }
            if sc.is_empty() {
                return out;
            }
            sc = sc.rfind("::").map_or("", |i| &sc[..i]);
        }
    }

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
