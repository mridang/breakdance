//! The PHP breaking-change rule set: the facts of both snapshots, the type relations they are
//! graded with, and one file per concept of comparison.

pub(crate) mod attr;
pub(crate) mod check;
pub(crate) mod detect;
pub(crate) mod helpers;
pub(crate) mod hit;
pub(crate) mod judge;
pub(crate) mod judge_access;
pub(crate) mod judge_arity;
pub(crate) mod judge_class;
pub(crate) mod judge_params;
pub(crate) mod judge_types;
pub(crate) mod judge_value;
pub(crate) mod load;
pub(crate) mod predicates;
pub(crate) mod rule;
pub(crate) mod side;
pub(crate) mod sym;
pub(crate) mod table;
pub(crate) mod table_second;
pub(crate) mod table_third;

use crate::ir::rule::Rule;
use rule::PhpRule;
use table::RULES_FIRST;
use table_second::RULES_SECOND;
use table_third::RULES_THIRD;

/// The PHP rules, one per kind in `breaking.txt`.
pub fn rules() -> Vec<Box<dyn Rule>> {
    RULES_FIRST
        .iter()
        .chain(RULES_SECOND.iter())
        .chain(RULES_THIRD.iter())
        .map(|&(id, message, check)| Box::new(PhpRule { id, message, check }) as Box<dyn Rule>)
        .collect()
}
