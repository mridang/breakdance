//! A type parameter of a declaration or a member, with its bound when it has one.

/// A type parameter and its bound.
pub(crate) struct TypeParam {
    pub(crate) name: String,
    pub(crate) bound: Option<String>,
}
