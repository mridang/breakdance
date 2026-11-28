//! Normalised IR: the snapshot's facts as typed `ir_` tables with normalised vocabulary columns
//! stored beside the raw words. It sits next to the diff engine, the Cozo rules and the store,
//! which it does not change. `ir::cli` is the `super-ast ir` command.

pub mod cli;
pub mod load;
pub mod migrate;
pub mod read;
pub mod rule;
pub mod rules;
pub mod schema;
pub mod vocab;
