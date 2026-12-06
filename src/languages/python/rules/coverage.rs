//! The Python reading of the complete comparison: a parameter's passing and a return type are
//! judged the way the named rules judge them, so a change they allow is not reported a second time
//! here.

use super::facts::{Annotation, ParamChange};
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::unexplained::{Coverage, Generic};

/// The Python coverage of the complete comparison. It pairs symbols by qualified name, as every
/// language does, and leaves the other changes to the generic safe rules.
pub(crate) struct Python;

impl Coverage for Python {
    /// A change in how a parameter is passed is safe when the kind rules of PARAMETER_KIND_CHANGED
    /// allow it and an optional parameter does not become required (PARAMETER_REQUIRED_CHANGED).
    /// Positional-only to `*args` is always safe, and positional or keyword-only to `*args` is safe
    /// once a `**kwargs` sits beside it, so those are not reported here.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::ParamPassing(at) => {
                ParamChange::new(pair.old.params(), pair.new.params()).passing_safe_at(*at)
            }
            Field::Returns => Self::returns_safe(pair),
            _ => Generic::safe(field, pair),
        }
    }
}

impl Python {
    /// A return annotation that appears where there was none is safe, and so is one that narrows,
    /// as RETURN_TYPE_CHANGED reads them. Only a disappearing or widening annotation is not.
    fn returns_safe(pair: SymbolPair<'_>) -> bool {
        match (pair.old.returns(), pair.new.returns()) {
            (Some(old), Some(new)) => Annotation::between(old, new).is_none_or(|c| c.narrows()),
            (None, _) => true,
            (Some(_), None) => false,
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
