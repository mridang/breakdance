//! One symbol graph: its header, its symbols and its relationships.

use super::relationship::Rel;
use super::symbol::Sym;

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

/// The header of a graph: the format version and the generator.
pub(crate) struct Meta {
    /// The format version of the graph.
    pub(crate) format_version: Option<Ver>,
    /// The tool that wrote the graph.
    pub(crate) generator: Option<String>,
}

/// A semantic version with a patch part.
#[derive(Clone, Copy)]
pub(crate) struct Ver {
    pub(crate) major: u64,
    pub(crate) minor: u64,
    pub(crate) patch: u64,
}

/// The module a graph describes.
pub(crate) struct ModuleInfo {
    /// The module name.
    pub(crate) name: String,
}
