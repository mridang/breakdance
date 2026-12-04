//! A member of a container as the container sees it, inherited ones included.

/// A member of a container, keyed the way the Cozo `jmem` relation keys it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Member {
    /// The symbol id after its first `#` (the whole id when there is none).
    pub sig: String,
    /// The qualified name of the declaring symbol.
    pub id: String,
}
