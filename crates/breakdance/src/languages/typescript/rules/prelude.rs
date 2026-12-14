//! The names every TypeScript rule reads: the rule contract, the shared rules core, the vocabulary
//! and the TypeScript facts, so a rule file imports them all in one line.

pub(crate) use super::facts::change::TypeScriptChange;
pub(crate) use super::facts::group::Group;
pub(crate) use super::facts::member::{Member, Passing};
pub(crate) use super::facts::pair::TypeScriptPair;
pub(crate) use super::facts::side::{Paths, TypeScriptSide};
pub(crate) use crate::ir::rule::{Category, Severity};
pub(crate) use crate::ir::rules::core::{
    change::Change, compare::Compare, hit::Hit, side::Side, spec::RuleSpec, symbol::Symbol,
};
pub(super) use crate::ir::taxonomy::Code;
pub(crate) use crate::ir::vocab::{Modifier, SymbolKind};
