//! The Go reading of the complete comparison: a change of alias, or of pointer receiver, that
//! leaves every Go caller working is safe here, the way the named Go rules judge it.

use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::unexplained::{Coverage, Generic};

/// Whether the pair is a function, or method, that became a variable holding a function with the
/// same parameters and results. Every call and every pass of the value works as before, so the
/// change is not a breaking kind change.
pub(crate) fn function_became_variable(pair: SymbolPair<'_>) -> bool {
    let (old, new) = (pair.old, pair.new);
    let same_param = |(a, b): (&Param, &Param)| {
        a.written_type() == b.written_type()
            && a.kind() == b.kind()
            && a.is_optional() == b.is_optional()
    };
    old.is_function_or_method()
        && new.source_kind() == "variable"
        && old.returns() == new.returns()
        && old.params().len() == new.params().len()
        && old.params().iter().zip(new.params()).all(same_param)
}

/// Whether every type parameter of the pair keeps its name and default, and its constraint is the
/// same, widens to `any`, or only gains terms: every term the old union had is still in the new
/// one. A wider constraint admits every type the narrower one did, so no caller stops compiling.
pub(crate) fn constraints_widened(pair: SymbolPair<'_>) -> bool {
    let before = pair.old.shape().type_params();
    let after = pair.new.shape().type_params();
    before.len() == after.len()
        && before.iter().zip(after).all(|(b, a)| {
            let widened = a.bounds().iter().all(|bound| bound == "any")
                || b.bounds().iter().all(|bound| a.bounds().contains(bound));
            b.name() == a.name() && b.default() == a.default() && widened
        })
}

/// Whether the pair is a struct or interface that is now an alias of a type in another package,
/// the way a type moved to a new package leaves its old name behind. Every use of the old name
/// still compiles, so the change of kind and of type is not breaking.
pub(crate) fn moved_behind_alias(pair: SymbolPair<'_>) -> bool {
    let target = pair.new.written_type().rsplit('/').next().unwrap_or("");
    matches!(pair.old.source_kind(), "struct" | "interface")
        && pair.new.source_kind() == "type_alias"
        && pair.new.has_modifier("alias")
        && !pair.new.written_type().is_empty()
        && target.contains('.')
}

/// The Go coverage of the complete comparison. It pairs symbols by qualified name, as the named Go
/// rules do, and counts two changes as safe that the generic rules do not allow.
pub(crate) struct Go;

impl Coverage for Go {
    /// The members of a type that is now an alias of a type that declares them are not gone.
    fn removed(change: &Change) -> Vec<&Symbol> {
        let gone = change.unpublished_by_name();
        gone.into_iter()
            .filter(|symbol| !super::object_declaration_removed::carried_by_alias(change, symbol))
            .collect()
    }

    /// A defined type that becomes an alias of the type it was defined from keeps every caller
    /// working, and so does a pointer receiver that becomes a value receiver: the value methods
    /// are in the method set of the pointer too. Every other change is judged by the generic rules.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::Kind if function_became_variable(pair) => true,
            Field::TypeParams if constraints_widened(pair) => true,
            Field::Kind | Field::Type if moved_behind_alias(pair) => true,
            Field::Value if pair.old.source_kind() == "variable" => true,
            Field::ModifierAdded if field.after() == "alias" => true,
            Field::ModifierRemoved if matches!(field.before(), "defined" | "pointer-receiver") => {
                true
            }
            _ => Generic::safe(field, pair),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
