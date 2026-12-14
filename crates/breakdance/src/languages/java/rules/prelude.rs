//! The names every Java rule reads: the rule contract, the shared rules core, the vocabulary and
//! the Java facts, so a rule file imports them all in one line.

pub(crate) use super::facts::api::{Api, fill_pairs};
pub(crate) use super::facts::inheritance::Inheritance;
pub(crate) use super::facts::member::{FIELDS, Member, TYPES};
pub(crate) use crate::ir::rule::{Category, Severity};
pub(crate) use crate::ir::rules::core::change::SymbolPair;
pub(crate) use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
pub(super) use crate::ir::taxonomy::Code;
pub(crate) use crate::ir::vocab::SymbolKind;
pub(crate) use std::collections::HashSet;
