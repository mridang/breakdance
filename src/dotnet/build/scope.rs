//! The type parameters in scope for a type, from its enclosing types and its own declaration.

use crate::dotnet::ctx::scope::{Scope, names_of};
use crate::dotnet::raw::node::Node;
use crate::dotnet::text::csharp::uid_of;
use std::collections::BTreeMap;

/// The type parameters in scope for a type: those of its enclosing types, outermost first, then its
/// own.
pub(crate) fn type_scope(
    t: &Node,
    by_uid: &BTreeMap<&str, &Node>,
    parent_type: Option<&str>,
) -> Scope {
    let mut chain: Vec<&str> = vec![];
    let mut p = parent_type;
    while let Some(pu) = p {
        if chain.len() > 32 {
            break;
        }
        chain.push(pu);
        p = by_uid
            .get(pu)
            .and_then(|n| uid_of(&n.parent))
            .filter(|x| by_uid.contains_key(x));
    }
    let mut scope = Scope::default();
    for pu in chain.iter().rev() {
        if let Some(n) = by_uid.get(pu) {
            scope.tps.extend(
                n.syntax
                    .as_ref()
                    .map(|s| names_of(&s.type_params))
                    .unwrap_or_default(),
            );
        }
    }
    scope.tps.extend(
        t.syntax
            .as_ref()
            .map(|s| names_of(&s.type_params))
            .unwrap_or_default(),
    );
    scope
}
