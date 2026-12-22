//! The Dart rule that a shared mixin gained an `on` constraint.

use super::prelude::*;
use crate::ir::taxonomy::Impact;

/// MIXIN_CONSTRAINT_ADDED catches a shared mixin that is now constrained to a type its old
/// constraints did not already imply.
///
/// Example: `mixin Audited` becomes `mixin Audited on Entity`. Every class that applies the mixin
/// and does not extend or implement `Entity` stops compiling.
///
/// It breaks users because the constraint is checked at every place the mixin is applied.
/// Exceptions: a constraint that an old constraint is a subtype of keeps every use working, and a
/// constraint that is removed or loosened is TYPE_SUPERTYPE_REMOVED's.
pub struct MixinConstraintAdded;

impl Compare for MixinConstraintAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "MIXIN_CONSTRAINT_ADDED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        codes: &[Code::ParentAdded],
        message: "public {symbol} is now constrained to {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let dart = DartChange::of(change);
        dart.facts_of(|pair| {
            let mixins = pair.old.is_kind(SymbolKind::Mixin) && pair.new.is_kind(SymbolKind::Mixin);
            let constraints = pair.new.shape().supertypes().iter();
            constraints
                .filter(|_| mixins)
                .filter(|(relation, _)| relation == "on")
                .filter(|(_, text)| !DartChange::on_implied(pair, text, dart.hierarchy()))
                .map(|(_, text)| {
                    Hit::about(pair.new, text.clone())
                        .after(text.clone())
                        .impact(Impact::Callers)
                })
                .collect::<Vec<_>>()
        })
    }
}
