//! The symbol-graph input: the serde shapes of one `<Module>.symbols.json` file and how it is read.

mod graph;
mod relationship;
mod signature;
mod symbol;

pub(crate) use graph::{Graph, read_graphs};
pub(crate) use relationship::Rel;
pub(crate) use symbol::{Frag, Sym};
