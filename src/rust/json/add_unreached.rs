//! Rustdoc JSON conversion of add_unreached, container_id, reexported_as.

use std::collections::BTreeSet;

use super::*;

impl Ctx<'_> {
    /// Non-public items that no public path reaches (`pub(crate)`, private) are in the dump when
    /// it documents private items. Each gets its definition path (`crate::module::Item`), so a
    /// public signature that names one resolves to a symbol instead of being dropped. Public
    /// items that no path reaches are still reported as unresolved, not emitted.
    pub(crate) fn add_unreached(&mut self, root_id: u64) {
        let mut stack = vec![(root_id, self.crate_name.clone())];
        let mut seen = BTreeSet::new();
        while let Some((mid, prefix)) = stack.pop() {
            if !seen.insert(mid) {
                continue;
            }
            for cid in self.children(mid) {
                let Some(item) = self.index.get(&cid).copied() else {
                    continue;
                };
                let (k, _) = item_kind(item);
                let Some(name) = item["name"].as_str() else {
                    continue;
                };
                if item["crate_id"].as_u64() != Some(0) {
                    continue;
                }
                let path = format!("{prefix}::{name}");
                if k == "module" {
                    stack.push((cid, path.clone()));
                }
                let definition = matches!(
                    k,
                    "struct"
                        | "enum"
                        | "union"
                        | "trait"
                        | "trait_alias"
                        | "function"
                        | "constant"
                        | "static"
                        | "type_alias"
                        | "module"
                );
                if definition && !is_public(item) && !self.canon.contains_key(&cid) {
                    self.canon.insert(cid, path);
                    self.private_parent.insert(cid, mid);
                }
            }
        }
    }

    pub(crate) fn container_id(&self, id: u64) -> Option<String> {
        let path = self.canon.get(&id)?;
        if let Some(module) = self.private_parent.get(&id) {
            return self.canon.get(module).cloned();
        }
        let via = *self.reach.get(&id)?.get(path)?;
        if via == id {
            return None;
        }
        self.canon.get(&via).cloned()
    }

    pub(crate) fn reexported_as(&self, id: u64) -> Vec<String> {
        let canon = self.canon.get(&id);
        self.reach
            .get(&id)
            .map(|m| {
                m.keys()
                    .filter(|p| Some(*p) != canon)
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    }
}
