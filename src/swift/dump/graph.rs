//! One symbol graph: its header, its symbols and its relationships.

use super::meta::Meta;
use super::module_info::ModuleInfo;
use super::rel::Rel;
use super::sym::Sym;

/// One graph: the header, the module it describes, and its records.
pub(crate) struct Graph {
    /// The format and generator the graph was written with.
    pub(crate) metadata: Option<Meta>,
    /// The module the graph describes.
    pub(crate) module: ModuleInfo,
    /// The symbols of the graph.
    pub(crate) symbols: Vec<Sym>,
    /// The relationships between the symbols.
    pub(crate) relationships: Vec<Rel>,
}
