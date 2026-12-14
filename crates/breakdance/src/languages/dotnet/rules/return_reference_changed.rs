//! The breakage rule for a method, property or indexer that starts or stops returning by
//! reference.

use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;
use crate::ir::vocab::SymbolKind;

/// Catches a method, property or indexer whose return switches between `ref` and by-value.
///
/// Old: `public ref int Pick()`. New: `public int Pick()`.
///
/// Why it breaks users: a caller that binds the result by reference (`ref int x = ref Pick();`)
/// or writes through it no longer compiles, and the compiled signature changes.
///
/// Exceptions: callables whose return is by reference on both sides or by value on both sides, and
/// `ref struct` types, which are not callables.
pub struct ReturnReferenceChanged;

impl Compare for ReturnReferenceChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_REFERENCE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ReturnPassingChanged],
        message: "{kind} {symbol} changed whether it returns by reference",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let callable = [
            SymbolKind::Method,
            SymbolKind::Property,
            SymbolKind::Subscript,
        ];
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| {
                let is_callable = callable.into_iter().any(|kind| pair.new.is_kind(kind));
                is_callable && pair.old.has_modifier("ref") != pair.new.has_modifier("ref")
            })
            .map(|pair| {
                let word = |symbol: &Symbol| {
                    if symbol.has_modifier("ref") {
                        "reference"
                    } else {
                        "value"
                    }
                };
                Hit::at(pair.new).change(word(pair.old), word(pair.new))
            })
            .collect()
    }
}
