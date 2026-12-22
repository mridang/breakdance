//! Breakage rule `ENUM_DISCRIMINANTS_UNDEFINED`.

use super::facts::Discriminants;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public enum that had defined discriminants no longer does.
///
/// Example: a fieldless enum gains a `Fields(u8)` variant, a `Drop` impl, or a `#[non_exhaustive]`
/// variant, so `Enum as u8` no longer compiles.
///
/// Why it breaks: downstream code that reads the discriminant through a numeric cast stops
/// compiling.
///
/// Exceptions: enums whose discriminants were already undefined on the old side. Rustdoc does not
/// write the explicit discriminant of a variant that has fields, so a change that only adds one is
/// not visible in the documentation and is not reported.
pub struct EnumDiscriminantsUndefined;

impl Compare for EnumDiscriminantsUndefined {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_DISCRIMINANTS_UNDEFINED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ValueRemoved],
        message: "public {symbol} lost defined discriminants: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["enum"])
            .into_iter()
            .filter_map(|p| {
                let before = Discriminants::of(change.base(), p.old);
                let after = Discriminants::of(change.head(), p.new);
                let causes = after.causes();
                let values = before.values();
                let values = if values.is_empty() {
                    "(implicit)".to_string()
                } else {
                    values
                };
                (before.defined() && !causes.is_empty())
                    .then(|| Hit::about(p.new, causes.join(", ")).before(values))
            })
            .collect()
    }
}
