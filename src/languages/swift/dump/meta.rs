//! The header of a graph: the format version and the generator.

use super::ver::Ver;

/// The header of a graph: the format version and the generator.
pub(crate) struct Meta {
    /// The format version of the graph.
    pub(crate) format_version: Option<Ver>,
    /// The tool that wrote the graph.
    pub(crate) generator: Option<String>,
}
