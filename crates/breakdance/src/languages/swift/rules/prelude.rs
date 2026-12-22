//! The names every Swift rule reads: the rule contract, the shared rules core, the vocabulary and
//! the Swift facts, so a rule file imports them all in one line.

pub(crate) use super::facts::api::SwiftChange;
pub(crate) use super::facts::member::Member;
pub(crate) use super::facts::pair::SwiftPair;
pub(crate) use super::facts::param::Passing;
pub(crate) use super::facts::types;
pub(crate) use crate::ir::rule::{Category, Severity};
pub(crate) use crate::ir::rules::core::{
    change::Change, compare::Compare, hit::Hit, spec::RuleSpec,
};
pub(super) use crate::ir::taxonomy::Code;
pub(crate) use crate::ir::vocab::SymbolKind;
