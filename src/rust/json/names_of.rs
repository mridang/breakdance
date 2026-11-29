//! Rustdoc JSON conversion of names_of.

use std::collections::BTreeSet;

use super::*;

impl Ctx<'_> {
    /// Public names visible in a module (or enum), explicit names shadowing glob imports.
    pub(crate) fn names_of(&self, mid: u64, stack: &mut Vec<u64>) -> Vec<Entry> {
        stack.push(mid);
        let mut explicit = vec![];
        let mut globs = vec![];
        let parent_is_enum = self
            .index
            .get(&mid)
            .is_some_and(|i| item_kind(i).0 == "enum");
        for cid in self.children(mid) {
            let Some(item) = self.index.get(&cid) else {
                continue;
            };
            let (k, inner) = item_kind(item);
            match k {
                "use" => {
                    if !is_public(item) {
                        continue;
                    }
                    let tid = inner["id"].as_u64();
                    if inner["is_glob"].as_bool() == Some(true) {
                        globs.push((tid, st(&inner["source"]).to_string()));
                    } else {
                        explicit.push(Entry {
                            name: st(&inner["name"]).to_string(),
                            target: tid,
                            ns: self.ns_of_target(tid),
                        });
                    }
                }
                "impl" | "struct_field" | "assoc_type" | "assoc_const" => {}
                "extern_crate" => {
                    if is_public(item) {
                        self.note(None, "`pub extern crate` re-export is not modelled");
                    }
                }
                _ => {
                    let name = item["name"].as_str();
                    if (is_public(item) || (parent_is_enum && k == "variant")) && name.is_some() {
                        explicit.push(Entry {
                            name: st(&item["name"]).to_string(),
                            target: Some(cid),
                            ns: ns_of_kind(k),
                        });
                    }
                }
            }
        }
        let mut seen: BTreeSet<(String, char)> =
            explicit.iter().map(|e| (e.name.clone(), e.ns)).collect();
        for (tid, source) in globs {
            let Some(t) = tid else { continue };
            if stack.contains(&t) {
                continue;
            }
            let local_container = self
                .index
                .get(&t)
                .is_some_and(|i| matches!(item_kind(i).0, "module" | "enum"));
            if local_container {
                for e in self.names_of(t, stack) {
                    if seen.insert((e.name.clone(), e.ns)) {
                        explicit.push(e);
                    }
                }
            } else {
                self.note(
                    None,
                    format!("glob re-export `{source}::*` of a foreign or unknown module is not expanded"),
                );
            }
        }
        stack.pop();
        explicit
    }
}
