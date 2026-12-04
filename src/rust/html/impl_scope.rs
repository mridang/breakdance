//! The impl block a member was declared in: the type it is for, the block's generics and where.

/// The `impl` a member belongs to, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImplScope {
    /// The type the block is for (`Trait for Type`, or the type alone).
    pub(crate) ty: String,
    pub(crate) generics: String,
    pub(crate) wheres: String,
}
