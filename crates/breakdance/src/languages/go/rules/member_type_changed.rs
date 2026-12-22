//! The MEMBER_TYPE_CHANGED rule: a public Go symbol that is not callable changed its declared type.

use super::type_params;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Breaking rule: a public non-callable symbol now has a different declared type, or a type alias
/// became a defined type.
///
/// It catches a public variable, field, or type whose declared type text differs between the two
/// snapshots, when both sides have the same source kind and neither side is a signature. An alias
/// that became a defined type is reported too, even when the written type is the same.
///
/// Example: a public variable `Limit` was `int` and is now `int64`. The rule reports
/// `public Limit changed type: int -> int64`.
///
/// It breaks users because values of the old type no longer assign to or compare with the new one.
///
/// Exceptions: a type that differs only in the names of the type parameters of its type is the
/// same type, a variable whose type is not written and cannot be read from its value, such as
/// `var V = New()`, has no type the pages show, so a change to or from it is not reported;
/// callables are left to the parameter and return rules, and symbols whose source kind
/// changed are left to OBJECT_KIND_CHANGED.
pub struct MemberTypeChanged;

impl Compare for MemberTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "public {symbol} changed type: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| {
                pair.same_source_kind()
                    && !pair.old.has_signature()
                    && !pair.new.has_signature()
                    && (pair.type_changed()
                        && !unknown_variable_type(*pair)
                        && !type_params::same(
                            (change.base(), pair.old, pair.old.written_type()),
                            (change.head(), pair.new, pair.new.written_type()),
                        )
                        || pair.alias_became_defined())
            })
            .map(|pair| {
                let (before, after) = if pair.alias_became_defined() {
                    (
                        format!("alias of {}", pair.old.written_type()),
                        format!("defined type {}", pair.new.written_type()),
                    )
                } else {
                    (
                        pair.old.written_type().to_string(),
                        pair.new.written_type().to_string(),
                    )
                };
                Hit::about(pair.new, pair.type_transition()).change(before, after)
            })
            .collect()
    }
}

/// Whether the pair is a variable one of whose sides has no type to compare: it names none and its
/// value is not a literal, so the page does not say what it is.
pub(crate) fn unknown_variable_type(pair: SymbolPair<'_>) -> bool {
    pair.old.source_kind() == "variable"
        && pair.new.source_kind() == "variable"
        && (pair.old.written_type().is_empty() || pair.new.written_type().is_empty())
}
