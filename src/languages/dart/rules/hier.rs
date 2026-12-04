//! The class hierarchy and the name facts of both snapshots.

use super::relations::tname;
use super::side::Side;
use crate::ir::vocab::SymbolKind;
use std::collections::{BTreeMap, BTreeSet};

const CORE_NAMES: [&str; 16] = [
    "int", "double", "num", "String", "bool", "Null", "Object", "dynamic", "void", "Never", "List",
    "Set", "Map", "Iterable", "Future", "Stream",
];

/// The class hierarchy and the name facts of both snapshots (the Cozo `tname`, `subn`, `names`).
pub(super) struct Hier {
    pub(super) edges: BTreeMap<String, BTreeSet<String>>,
    pub(super) names: BTreeSet<String>,
    pub(super) known: BTreeSet<String>,
}

impl Hier {
    /// Collects the declared supertypes, the written type names and the class names of both sides.
    pub(super) fn new(sides: &[&Side]) -> Self {
        let mut edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut names = BTreeSet::new();
        let mut known: BTreeSet<String> = CORE_NAMES.iter().map(|s| s.to_string()).collect();
        for side in sides {
            for (q, texts) in &side.supers {
                let Some(sub) = side.syms.get(q) else {
                    continue;
                };
                for text in texts {
                    edges
                        .entry(sub.name.clone())
                        .or_default()
                        .insert(tname(text));
                }
            }
            for texts in side
                .params
                .values()
                .flatten()
                .map(|p| p.ty.as_str())
                .chain(side.returns.values().map(String::as_str))
                .chain(side.attrs.values().map(String::as_str))
                .chain(side.supers.values().flatten().map(String::as_str))
            {
                names.insert(tname(texts));
            }
            for s in side.syms.values() {
                let class_like = matches!(
                    s.kind,
                    Some(
                        SymbolKind::Class
                            | SymbolKind::Interface
                            | SymbolKind::Mixin
                            | SymbolKind::Enum
                    )
                );
                if class_like && s.parent.is_none() {
                    known.insert(s.name.clone());
                }
            }
        }
        Hier {
            edges,
            names,
            known,
        }
    }
}
