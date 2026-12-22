//! PROPERTY_REQUIRED_CHANGED: an optional interface member becomes required.

use super::prelude::*;

/// PROPERTY_REQUIRED_CHANGED: an optional interface member becomes required.
///
/// Example: old `interface Opts { retries?: number }`, new `interface Opts { retries: number }`.
/// Why: object literals that omit the member, and every implementer, stop compiling.
/// Exceptions: optional members of classes, which the rule does not compare.
pub struct PropertyRequiredChanged;

impl Compare for PropertyRequiredChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_REQUIRED_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "{symbol} became required",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let interfaces = change.head().groups_named(|g| g == Group::Interface);
        change.grouped_hits(|pair| {
            let on_interface = interfaces.contains(pair.new.container());
            (pair.old.is_optional() && !pair.new.is_optional() && on_interface)
                .then(|| pair.new.hit("optional -> required").modifier("required"))
        })
    }
}
