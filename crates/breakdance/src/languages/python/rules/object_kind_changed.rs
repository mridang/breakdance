//! OBJECT_KIND_CHANGED (Griffe's ObjectChangedKindBreakage): a member at the same path has a
//! different Griffe kind on the two sides. Unresolved kinds are never paired, so they never match.

use super::prelude::*;

/// Catches a public member whose Griffe kind changes at the same path, such as a function that
/// becomes an attribute.
/// Old: `pkg.f` is a function; new: `pkg.f` is an attribute.
/// Callers that use the member in its old shape, such as calling it, fail once it has the new kind.
/// Exceptions: members whose kind has no Griffe equivalent are never paired, so they are never
/// compared, and a function that is kept as an alias of another function that takes the same calls,
/// `old_name = new_name`.
pub struct ObjectKindChanged;

impl Compare for ObjectKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "{symbol} changed kind ({detail})",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change).hits(MemberPair::kind_changed, |pair| {
            let (before, after) = pair.kinds();
            let alias = PyChange::kept_as_alias(change, pair.old, pair.new);
            (!alias)
                .then(|| Hit::about(pair.new, format!("{before} -> {after}")).change(before, after))
                .into_iter()
                .collect()
        })
    }
}
