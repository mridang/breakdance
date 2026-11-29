//! Rustdoc JSON conversion of compute_reachability.

use std::collections::BTreeSet;

use super::*;

impl Ctx<'_> {
    pub(crate) fn compute_reachability(&mut self, root_id: u64) {
        let root_path = self.crate_name.clone();
        self.reach
            .entry(root_id)
            .or_default()
            .insert(root_path.clone(), root_id);
        let mut visited = BTreeSet::new();
        visited.insert((root_id, root_path.clone()));
        self.walk(root_id, &root_path, &mut visited, &mut vec![root_id]);
        let ids: Vec<u64> = self.reach.keys().copied().collect();
        for id in ids {
            let kind = item_kind(self.index[&id]).0;
            if matches!(kind, "variant") {
                continue;
            }
            let set = &self.reach[&id];
            let defn = self.defn_path(id).filter(|d| set.contains_key(d));
            let pick = defn.unwrap_or_else(|| {
                set.keys()
                    .min_by_key(|p| (p.matches("::").count(), (*p).clone()))
                    .cloned()
                    .unwrap_or_default()
            });
            self.canon.insert(id, pick);
        }
        self.add_unreached(root_id);
    }
}
