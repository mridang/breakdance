//! The unique reference of a symbol.

/// The unique reference of a symbol.
#[derive(Clone)]
pub(crate) struct Ident {
    /// The USR that identifies the symbol across the graphs.
    pub(crate) precise: String,
}
