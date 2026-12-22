//! The type rules: the written type of a property or alias, and the return type of a callable.

use super::prelude::*;

/// MEMBER_TYPE_CHANGED catches a public symbol with no signature whose written type changes.
///
/// Old: `public typealias Handler = (Int) -> Void`. New: `public typealias Handler = (String) ->
/// Void`. Code that passes a value of the old type fails to compile against the new one.
///
/// It breaks users because the type a property, alias or constant promises is part of its contract.
/// Exceptions: a symbol with a signature is not compared here, and a symbol that gains or loses its
/// type entirely is not reported, since it is not a change between two written types.
pub struct MemberTypeChanged;

impl Compare for MemberTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "public {symbol} changed its type from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.pair_hits(|pair| {
            let (from, to) = pair.type_change()?;
            if types::Renames::of(change, pair).same(from, to) {
                return None;
            }
            Some(
                Hit::at(pair.new)
                    .change(from, to)
                    .with("from", from)
                    .with("to", to),
            )
        })
    }
}
