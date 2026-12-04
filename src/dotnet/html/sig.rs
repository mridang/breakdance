//! The .NET data a DocFX entry carries beyond the shared fields.

use super::links::Links;
use crate::base::html::Entry;

/// What a .NET entry carries beyond the shared fields. A member leaves the page-level fields
/// empty; an enum case row has no `uid`.
#[derive(Default)]
pub(crate) struct Sig {
    pub(crate) uid: Option<String>,
    pub(crate) decl: String,
    pub(crate) tparams: Vec<String>,
    pub(crate) namespace: String,
    pub(crate) assembly: String,
    pub(crate) implements: Vec<String>,
    pub(crate) links: Links,
}

/// A type or member entry as the .NET reader returns it.
pub(crate) type Item = Entry<Sig>;
