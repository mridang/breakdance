//! The Ruby reading of the complete comparison: a public member that a superclass still provides
//! is not a removal, the way OBJECT_DECLARATION_REMOVED reads it.

use super::facts::member::Member;
use super::facts::params::Passing;
use super::facts::ruby_change::RubyChange;
use crate::ir::rules::core::Change;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::unexplained::Coverage;
use crate::ir::rules::core::unexplained::Generic;
use crate::ir::vocab::ParamKind;

/// The Ruby coverage of the complete comparison. It pairs symbols by qualified name, as the named
/// Ruby rules do, and leaves out a removed public symbol that the new snapshot still reaches
/// through an ancestor or the other scope, so a method moved to a superclass is not reported.
pub(crate) struct Ruby;

/// The kinds a catch-all `*args` accepts.
const POSITIONAL: &[ParamKind] = &[ParamKind::PositionalOnly, ParamKind::PositionalOrKeyword];

impl Coverage for Ruby {
    /// Losing the old superclass is safe when the new superclass inherits from it, the way
    /// CLASS_SUPERCLASS_CHANGED reads it.
    fn safe_in(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        let narrowed = || {
            let (before, after) = (pair.old.superclass()?, pair.new.superclass()?);
            let lost = field.before() == format!("extends {before}");
            Some(lost && RubyChange::of(change).is_subclass_of(&after, &before))
        };
        let widened = || match field.field() {
            Field::ParamPassing(at) => {
                let (old, new) = (pair.old.parameter_at(*at)?, pair.new.parameter_at(*at)?);
                let accepted = match new.passing()? {
                    ParamKind::VarPositional => POSITIONAL,
                    ParamKind::VarKeyword => &[ParamKind::KeywordOnly][..],
                    _ => return None,
                };
                Some(accepted.contains(&old.passing()?))
            }
            _ => None,
        };
        if widened().unwrap_or(false) {
            return true;
        }
        let removed = matches!(field.field(), Field::SupertypeRemoved);
        (removed && narrowed().unwrap_or(false)) || Generic::safe(field, pair)
    }

    /// Every public symbol that is no longer public API, unless the new snapshot still reaches it.
    fn removed(change: &Change) -> Vec<&Symbol> {
        let ruby = RubyChange::of(change);
        change
            .unpublished_by_name()
            .into_iter()
            .filter(|symbol| !ruby.is_moved(symbol))
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
