//! TYPE_SUPERTYPE_REMOVED (Griffe's ClassRemovedBaseBreakage): a base class of the old class is not
//! among the bases of the new class at the same path. A base is compared by its canonical name
//! (see `Comparison::canonical_base`), so an import alias of the same target is the same base.

use super::prelude::*;

/// Catches a base class the old class inherited from that the new class no longer lists.
/// Old: `class C(Base)`; new: `class C:`.
/// Code that relies on `isinstance(c, Base)` or on the methods `Base` provides breaks at run time.
/// Exceptions: a base written under an import alias of the same target counts as the same base.
pub struct TypeSupertypeRemoved;

impl Compare for TypeSupertypeRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_SUPERTYPE_REMOVED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        codes: &[Code::ParentRemoved],
        message: "{symbol} no longer inherits from {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let py = PyChange::of(change);
        py.hits(MemberPair::is_class, |pair| {
            py.removed_bases(pair)
                .into_iter()
                .map(|base| Hit::about(pair.new, base.clone()).before(base))
                .collect()
        })
    }
}
