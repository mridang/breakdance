//! Converts the analyzer JSON dump (the same shape the HTML reader produces) into a snapshot: the ids, kinds, members, types and origins of each declaration.

mod accessors;
mod adapt;
mod annotations;
mod builtins;
mod callable;
mod ctx;
mod fields;
mod helpers;
mod kinds;
mod members;
mod package;
mod routines;
mod scope;
mod sections;
mod signature;
mod supertypes;
mod symbol;
mod top_level;
mod type_ref;

pub(crate) use adapt::adapt_value;
pub(crate) use builtins::BUILTINS;
pub(crate) use helpers::{Obj, norm};
