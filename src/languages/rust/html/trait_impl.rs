//! One trait implementation listed on a type's page, with the members it provides.

/// A trait implementation: the trait as written, the block's generics and where, and the names of
/// the items it defines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TraitImpl {
    pub(crate) trait_text: String,
    pub(crate) generics: String,
    pub(crate) wheres: String,
    pub(crate) items: Vec<String>,
}
