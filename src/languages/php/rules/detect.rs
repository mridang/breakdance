//! Runs one check over the old and new snapshots and collects the hits it finds.

use crate::ir::vocab::SymbolKind;
use crate::languages::php::rules::check::*;
use crate::languages::php::rules::hit::*;
use crate::languages::php::rules::judge::*;
use crate::languages::php::rules::side::*;

/// Runs one check over both snapshots and returns the hits it finds. Added symbols have no old
/// counterpart, so the interface-method check walks the new side instead.
pub(crate) fn detect(check: Check, old: &Side, new: &Side) -> Vec<Hit> {
    if check == Check::InterfaceMethodAdded {
        return new
            .symbols
            .iter()
            .filter(|(q, n)| {
                !old.symbols.contains_key(*q)
                    && n.kind == Some(SymbolKind::Method)
                    && n.parent
                        .as_deref()
                        .and_then(|p| new.get(p))
                        .is_some_and(|owner| owner.kind == Some(SymbolKind::Interface))
            })
            .map(|(q, _)| hit(q, "added"))
            .collect();
    }
    let mut hits = Vec::new();
    for (qualified, o) in &old.symbols {
        if let Some(n) = new.get(qualified) {
            hits.extend(judge(check, qualified, old, new, o, n));
        }
    }
    hits
}
