//! The names every Dart rule reads: the rule contract, the shared rules core, the vocabulary and
//! the Dart facts, so a rule file imports them all in one line.

pub(crate) use super::facts::dart_change::DartChange;
pub(crate) use super::facts::param::Passing;
pub(crate) use super::facts::type_change::TypeChange;
pub(crate) use crate::ir::rule::{Category, Severity};
pub(crate) use crate::ir::rules::core::{
    change::Change, compare::Compare, hit::Hit, spec::RuleSpec, symbol::Symbol,
};
pub(super) use crate::ir::taxonomy::Code;
pub(crate) use crate::ir::vocab::{SymbolKind, Visibility};
