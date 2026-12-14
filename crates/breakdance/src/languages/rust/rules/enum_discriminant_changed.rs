//! Breakage rule `ENUM_DISCRIMINANT_CHANGED`.

use super::facts::DiscriminantValue;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public enum variant's discriminant changed to a different number.
///
/// Example: `pub enum Code { First = 1, Second }` becomes `pub enum Code { First = 2, Second }`.
/// Rustdoc writes the discriminant of every fieldless variant, so an implicit value that shifts
/// because an earlier variant changed is reported on the variant whose number moved.
///
/// Why it breaks: a numeric cast, a `repr` layout or an FFI caller that stores the value sees a
/// different number.
///
/// Exceptions: variants whose discriminant is not written on either side, and discriminants that
/// are written in another form with the same number, such as `2` and `0x2`. A constant expression
/// that does not read as a number is not compared.
pub struct EnumDiscriminantChanged;

impl Compare for EnumDiscriminantChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_DISCRIMINANT_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueChanged],
        message: "public {symbol} changed discriminant: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["enum_case"])
            .into_iter()
            .filter_map(|p| {
                let from = DiscriminantValue::of(p.old)?.number()?;
                let to = DiscriminantValue::of(p.new)?.number()?;
                (from != to).then(|| {
                    let name = p.new.name();
                    Hit::about(p.new, format!("{name} from {from} to {to}"))
                        .change(from.to_string(), to.to_string())
                })
            })
            .collect()
    }
}
