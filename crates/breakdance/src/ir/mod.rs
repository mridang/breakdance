//! Normalised IR: the snapshot's facts as typed `ir_` tables with normalised vocabulary columns
//! stored beside the raw words. It sits beside the store,
//! which it does not change. `ir::cli` is the `breakdance ir` command.

pub mod cli;
pub mod load;
pub mod migrate;
pub mod read;
pub mod render;
pub mod repo_files;
pub mod rule;
pub mod rules;
pub mod schema;
pub mod taxonomy;
pub mod vocab;

/// The `ir_attribute` key that keeps [`crate::model::Location::linked`].
pub(crate) const LINKED_ATTRIBUTE: &str = "location.linked";
