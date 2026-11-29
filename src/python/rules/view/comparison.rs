//! The containers both snapshots share, and the member pairs and comparison a rule reads.

use super::side::{Side, griffe_kind};
use crate::ir::schema::SymbolRow;
use crate::ir::vocab::SymbolKind;
use std::collections::HashSet;

/// Qualified names of the containers Griffe recurses into (`okcls` in the Cozo rules): every
/// package on both sides, then every module or class of the same Griffe kind on both sides
/// inside one of those.
pub(super) fn containers(old: &Side, new: &Side) -> HashSet<String> {
    let mut ok: HashSet<String> = old
        .symbols
        .iter()
        .filter(|s| s.kind == Some(SymbolKind::Package))
        .filter(|s| {
            new.symbol(&s.qualified_name)
                .is_some_and(|n| n.kind == Some(SymbolKind::Package))
        })
        .map(|s| s.qualified_name.clone())
        .collect();
    loop {
        let mut grew = false;
        for s in &old.symbols {
            let Some(parent) = old.container_name(s) else {
                continue;
            };
            if !ok.contains(parent) || ok.contains(&s.qualified_name) {
                continue;
            }
            let Some(n) = new.member(&s.qualified_name) else {
                continue;
            };
            let kind = griffe_kind(s.kind);
            if kind == griffe_kind(n.kind) && matches!(kind, Some("module") | Some("class")) {
                ok.insert(s.qualified_name.clone());
                grew = true;
            }
        }
        if !grew {
            return ok;
        }
    }
}

/// An old public member of a container both sides share, with the new member at its path.
pub struct OldMember<'a> {
    /// The old-side symbol.
    pub old: &'a SymbolRow,
    /// The new-side symbol, if it exists there.
    pub new: Option<&'a SymbolRow>,
}

/// An old member and the new member at the same path, with both Griffe kinds (`pair`).
pub struct Pair<'a> {
    /// The old-side symbol.
    pub old: &'a SymbolRow,
    /// The new-side symbol.
    pub new: &'a SymbolRow,
    /// The Griffe kind of the old symbol.
    pub go: &'static str,
    /// The Griffe kind of the new symbol.
    pub gn: &'static str,
}

/// The two snapshots of one comparison, ready for the Python rules.
pub struct Comparison {
    pub(super) old: Side,
    pub(super) new: Side,
    pub(super) containers: HashSet<String>,
}
