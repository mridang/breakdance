//! Breakage rule `PARAMETER_TYPE_WIDENED`.

use super::parameter_type_changed::ParameterTypeChanged;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A parameter of a public function or inherent method changed from a concrete type to
/// `impl Trait`.
///
/// Example: `fn sum(a: Vec<i32>)` becomes `fn sum(a: impl IntoIterator<Item = i32>)`.
///
/// It is a review finding, not a break: a caller that passes the old type usually still compiles,
/// but whether that type implements the trait is not on the page, and a call that inferred its
/// argument from the parameter, such as `sum(items.collect())`, no longer can. Exceptions: a trait
/// method, where every implementation has to follow, and a bound whose `Item` differs from the old
/// element type, which PARAMETER_TYPE_CHANGED reports.
pub struct ParameterTypeWidened;

impl Compare for ParameterTypeWidened {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_WIDENED",
        severity: Severity::Review,
        category: Category::Type,
        codes: &[Code::ParameterTypeChanged],
        message: "public {symbol} parameter {detail} now accepts any type with the bound",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        ParameterTypeChanged::changed(change, true)
    }
}
