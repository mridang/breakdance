//! The PARAMETER_TYPE_CHANGED rule: a parameter of a public Go function or method changed type.

use super::function_value_type_changed::FunctionValueTypeChanged;
use super::type_params;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;

/// Breaking rule: a parameter of a public function or method has a different type in the new
/// snapshot, matched by its position.
///
/// It catches each parameter whose written type differs from the parameter at the same position
/// in the new signature, and each parameter that became variadic or stopped being variadic, since
/// the function type changes either way. A parameter with no counterpart at its position is left
/// to the removal and addition rules.
///
/// Example: `Load(path string)` became `Load(path []byte)`. The rule reports
/// `public example.com/lib.Load changed parameter path: string -> []byte`. `Join(a int)` became
/// `Join(a ...int)`, which reports `public example.com/lib.Join changed parameter a: positional ->
/// variadic`.
///
/// It breaks users because callers pass values of the old type, which no longer compile.
///
/// Exceptions: a parameter whose type and passing are unchanged is not reported, a type that
/// differs only in the names of the type parameters is the same type, a type that only reads
/// differently (`interface{}` and `any`, `byte` and `uint8`, an alias and its type) is the same
/// type, a channel parameter of a function that became receive-only keeps every call compiling and
/// is left to FUNCTION_VALUE_TYPE_CHANGED, and a symbol that is not a function or method is
/// ignored.
pub struct ParameterTypeChanged;

impl Compare for ParameterTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ParameterTypeChanged, Code::ParameterPassingChanged],
        message: "public {symbol} changed parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.old.is_function_or_method())
            .flat_map(|pair| {
                pair.old
                    .params()
                    .iter()
                    .filter_map(move |param| {
                        pair.new
                            .parameter_at(param.position())
                            .and_then(|counterpart| Self::changed(change, pair, param, counterpart))
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

impl ParameterTypeChanged {
    /// The hit for the change from `param` to its counterpart in `symbol`: the type change when the
    /// written type differs, otherwise the change of passing (positional to variadic and back).
    fn changed(
        change: &Change,
        pair: SymbolPair<'_>,
        param: &Param,
        counterpart: &Param,
    ) -> Option<Hit> {
        let symbol: &Symbol = pair.new;
        let renamed = type_params::same(
            (change.base(), pair.old, param.written_type()),
            (change.head(), pair.new, counterpart.written_type()),
        );
        let value_only = param.kind() == counterpart.kind()
            && FunctionValueTypeChanged::argument(
                change,
                pair,
                param.written_type(),
                counterpart.written_type(),
            );
        if param.type_differs_from(counterpart) && !renamed && !value_only {
            Some(
                Hit::about(symbol, param.change_detail(counterpart))
                    .code(Code::ParameterTypeChanged)
                    .parameter(param.name())
                    .change(param.written_type(), counterpart.written_type()),
            )
        } else if param.kind() != counterpart.kind() {
            Some(
                Hit::about(
                    symbol,
                    format!(
                        "{}: {} -> {}",
                        param.name(),
                        param.kind(),
                        counterpart.kind()
                    ),
                )
                .code(Code::ParameterPassingChanged)
                .parameter(param.name())
                .change(param.kind(), counterpart.kind()),
            )
        } else {
            None
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "parameter_type_changed.test.rs"]
mod tests;
