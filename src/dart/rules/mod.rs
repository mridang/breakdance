//! The Dart breaking-change rule set: the facts of both snapshots, the type relations they are
//! graded with, and one file per concept of comparison.

mod breakage;
mod classes;
mod constants;
mod facts;
mod fields;
mod hier;
mod hit;
mod load;
mod load_params;
mod load_relations;
mod load_signatures;
mod load_symbols;
mod members;
mod objects;
mod parameter_changes;
mod parameters;
mod relations;
mod returns;
mod side;
mod subtype;
mod sym;
mod table;
mod table_rest;
mod visibility;

use crate::ir::rule::Rule;

pub use relations::{tname, tnull};

/// The Dart rules, in the order `ir check` runs them.
pub fn rules() -> Vec<Box<dyn Rule>> {
    table::RULES_FIRST
        .iter()
        .chain(table_rest::RULES_REST.iter())
        .map(|r| Box::new(*r) as Box<dyn Rule>)
        .collect()
}
