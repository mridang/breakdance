//! The Go reading of the complete comparison: a change of alias, or of pointer receiver, that
//! leaves every Go caller working is safe here, the way the named Go rules judge it.

use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::param::Param;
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
/// same or widens to `any`. A wider constraint admits every type the narrower one did, so no caller
/// stops compiling.
pub(crate) fn constraints_widened(pair: SymbolPair<'_>) -> bool {
    let before = pair.old.shape().type_params();
    let after = pair.new.shape().type_params();
    before.len() == after.len()
        && before.iter().zip(after).all(|(b, a)| {
            let widened = a.bounds().iter().all(|bound| bound == "any");
            b.name() == a.name()
                && b.default() == a.default()
                && (b.bounds() == a.bounds() || widened)
        })
}

/// The Go coverage of the complete comparison. It pairs symbols by qualified name, as the named Go
/// rules do, and counts two changes as safe that the generic rules do not allow.
pub(crate) struct Go;

impl Coverage for Go {
    /// A finding that a type no longer implements an interface, gained a method, gained a field or
    /// has a field tag changed says nothing about its own methods and fields, so a method whose
    /// receiver changed is still reported on its own.
    fn explains_members(rule: &str) -> bool {
        !matches!(
            rule,
            "TYPE_INTERFACE_REMOVED"
                | "INTERFACE_METHOD_ADDED"
                | "STRUCT_FIELD_ADDED"
                | "STRUCT_NOT_COMPARABLE"
                | "STRUCT_TAG_NAME_CHANGED"
                | "PROMOTED_FIELD_AMBIGUOUS"
        )
    }

    /// A defined type that becomes an alias of the type it was defined from keeps every caller
    /// working, and so does a pointer receiver that becomes a value receiver: the value methods
    /// are in the method set of the pointer too. Every other change is judged by the generic rules.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::Kind if function_became_variable(pair) => true,
            Field::TypeParams if constraints_widened(pair) => true,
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
