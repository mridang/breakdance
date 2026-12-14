//! The names every PHP rule reads: the rule contract, the shared rules core, the vocabulary and
//! the PHP facts, so a rule file imports them all in one line.

pub(crate) use super::facts::param::Passing;
pub(crate) use super::facts::php_change::{CLASS_LIKE, Graded, PhpChange};
pub(crate) use crate::ir::rule::{Category, Severity};
pub(crate) use crate::ir::rules::core::symbol::Symbol;
pub(crate) use crate::ir::rules::core::{
    change::Change, compare::Compare, hit::Hit, spec::RuleSpec,
};
pub(super) use crate::ir::taxonomy::{Code, Impact};
pub(crate) use crate::ir::vocab::{Modifier, SymbolKind};
