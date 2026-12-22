//! The kind rule: a public symbol that keeps its name but changes its declaration kind.

use super::prelude::*;

/// OBJECT_KIND_CHANGED catches a public symbol whose declaration kind changes between the
/// snapshots.
///
/// Old: `public var limit: Int`. New: `public func limit() -> Int`. Code that reads `limit` as a
/// property or assigns to it stops compiling.
///
/// It breaks users because the same name now means another kind of declaration. Exceptions: a
/// variable that becomes a constant keeps its kind family, so it is not reported; the readonly
/// rule covers that change instead, and a type that stays reachable under its old name as a
/// typealias of a type of the same kind, as after a rename that keeps the old name.
pub struct ObjectKindChanged;

impl Compare for ObjectKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "public {symbol} changed kind from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.pair_hits(|pair| {
            (pair.kind_changed() && !change.is_kept_as_alias(pair)).then(|| {
                Hit::at(pair.new)
                    .change(pair.old.display_kind(), pair.new.display_kind())
                    .with("from", pair.old.display_kind())
                    .with("to", pair.new.display_kind())
            })
        })
    }
}
