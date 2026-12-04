//! Rustdoc JSON conversion of walk, defn_path.

use std::collections::BTreeSet;

use super::*;

impl Ctx<'_> {
    /// Walks the public names of `mid` and the modules they reach. A module already on the
    /// `ancestors` chain is not entered again, so a re-export cycle (`pub mod a { pub use super::a;
    /// }`)
    /// ends after one extra level instead of recursing with a longer path each time.
    pub(crate) fn walk(
        &mut self,
        mid: u64,
        prefix: &str,
        visited: &mut BTreeSet<(u64, String)>,
        ancestors: &mut Vec<u64>,
    ) {
        let entries = self.names_of(mid, &mut vec![]);
        for e in entries {
            let path = format!("{prefix}::{}", e.name);
            let Some(t) = e.target else {
                self.note(Some(path), "re-export without a resolvable target");
                continue;
            };
            if let Some(item) = self.index.get(&t) {
                let is_module = item_kind(item).0 == "module";
                self.reach.entry(t).or_default().insert(path.clone(), mid);
                if is_module && !ancestors.contains(&t) && visited.insert((t, path.clone())) {
                    ancestors.push(t);
                    self.walk(t, &path, visited, ancestors);
                    ancestors.pop();
                }
            } else if self.paths.contains_key(&t) {
                self.ext_reexports.push((path, mid, t));
            } else {
                self.note(Some(path), "re-export target is unknown to the input");
            }
        }
    }

    pub(crate) fn defn_path(&self, id: u64) -> Option<String> {
        let p = self.paths.get(&id)?;
        if p["crate_id"].as_u64() != Some(0) {
            return None;
        }
        let segs: Vec<&str> = p["path"].as_array()?.iter().map(st).collect();
        if segs.is_empty() {
            return None;
        }
        let mut v = vec![self.crate_name.as_str()];
        v.extend(&segs[1..]);
        Some(v.join("::"))
    }
}
