//! The page-level parts of a type page that its sections yield.

use super::sig::Item;

/// The declaration, docs, type parameters and members that a type page's sections hold.
#[derive(Default)]
pub(crate) struct TypeBody {
    pub(crate) decl: String,
    pub(crate) docs: String,
    pub(crate) tparams: Vec<String>,
    pub(crate) members: Vec<Item>,
}
