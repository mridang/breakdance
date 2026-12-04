//! The names a declaration uses, each mapped to its USR or to the marker of a generic parameter in
//! scope.

use super::types::TYPE_PARAM;
use crate::languages::swift::dump::Sym;
use std::collections::BTreeMap;

/// Maps each type name a symbol's declaration uses to its USR, or to [`TYPE_PARAM`] for a generic
/// parameter in scope (its own, or one of an enclosing type).
pub(crate) fn lookup(s: &Sym) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    let sig = s.sig.as_ref();
    let all = s
        .decl
        .iter()
        .chain(sig.into_iter().flat_map(|f| f.returns.iter()))
        .chain(
            sig.into_iter()
                .flat_map(|f| f.parameters.iter().flat_map(|p| p.decl.iter())),
        );
    for f in all {
        if f.kind == "typeIdentifier"
            && let Some(p) = &f.precise
        {
            m.entry(f.spelling.clone()).or_insert_with(|| p.clone());
        }
    }
    let own = s
        .generics
        .iter()
        .flat_map(|g| g.parameters.iter().map(|p| &p.name));
    for n in own.chain(s.outer_tparams.iter()) {
        m.entry(n.clone()).or_insert_with(|| TYPE_PARAM.to_string());
    }
    m
}
