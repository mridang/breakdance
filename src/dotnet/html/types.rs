//! Records that the HTML reader keeps for pages, members and links.

use crate::base::html::Entry;
use std::collections::BTreeMap;

/// Link text to uid, for every linked type on the page and the page's own type.
pub(crate) type Links = BTreeMap<String, String>;

#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) enum Pending {
    #[default]
    Nothing,
    Decl,
    Syntax,
    TypeParams,
    Other,
}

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
