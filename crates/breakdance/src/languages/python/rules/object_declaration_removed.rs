//! OBJECT_DECLARATION_REMOVED (Griffe's ObjectRemovedBreakage): a public member of a shared
//! container in the old snapshot has no member with the same qualified name in the new one.

use super::prelude::*;

/// Catches a public member of a container that both snapshots share and the new snapshot no longer
/// has.
/// Old: `pkg.mod.f` is a public function; new: `pkg.mod` has no `f`. Old: `class C` with a public
/// method `m`; new: `m` is gone.
/// Callers that import or call the member fail at import or call time.
/// Exceptions: members of a private container, and members of a container that is missing from one
/// side.
pub struct ObjectDeclarationRemoved;

impl Compare for ObjectDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change)
            .removed()
            .into_iter()
            .map(Hit::at)
            .collect()
    }
}
