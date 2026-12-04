//! Loads the symbols of one snapshot, their values, and the public set: a symbol is public when it
//! and every ancestor are public.

use super::side::Side;
use super::sym::Sym;
use crate::ir::schema::SymbolRow;
use crate::ir::vocab::Visibility;
use std::collections::{HashMap, HashSet};

/// The ids of the public symbols whose ancestors are all public: a fixpoint over the parent links.
fn public_ids(rows: &[SymbolRow]) -> HashSet<i64> {
    let mut public_ids: HashSet<i64> = HashSet::new();
    let mut changed = true;
    while changed {
        changed = false;
        for r in rows {
            if r.visibility != Some(Visibility::Public) || public_ids.contains(&r.id) {
                continue;
            }
            let ancestors_public = match r.parent_id {
                None => true,
                Some(p) => public_ids.contains(&p),
            };
            if ancestors_public {
                public_ids.insert(r.id);
                changed = true;
            }
        }
    }
    public_ids
}

impl Side {
    /// Adds every symbol, its public flag and its written value.
    pub(super) fn add_symbols(&mut self, rows: &[SymbolRow], qname: &HashMap<i64, String>) {
        let public_ids = public_ids(rows);
        for r in rows {
            self.syms.insert(
                r.qualified_name.clone(),
                Sym {
                    kind: r.kind,
                    kind_word: r
                        .kind
                        .map(|k| k.as_str().to_string())
                        .unwrap_or_else(|| r.source_kind.clone()),
                    name: r.name.clone(),
                    visibility: r.visibility,
                    internal: r.internal,
                    parent: r.parent_id.and_then(|p| qname.get(&p).cloned()),
                    file: r.file.clone(),
                    line: r.line,
                },
            );
            if public_ids.contains(&r.id) {
                self.pubsym.insert(r.qualified_name.clone());
            }
            if let Some(value) = &r.value {
                self.values.insert(r.qualified_name.clone(), value.clone());
            }
        }
    }
}
