//! The kind of a symbol, as the graph names it.

/// The kind of a symbol.
#[derive(Clone)]
pub(crate) struct KindInfo {
    /// The kind identifier, such as `swift.struct`.
    pub(crate) identifier: String,
}
