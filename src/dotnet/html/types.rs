//! Records that the HTML reader keeps for pages, members and links.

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

/// One member heading (`h4` with `data-uid`), or one enum case row (no uid).
pub(crate) struct Member {
    pub(crate) uid: Option<String>,
    pub(crate) kind: Option<&'static str>,
    pub(crate) decl: String,
    pub(crate) docs: String,
    pub(crate) tparams: Vec<String>,
}

/// One DocFX type page.
pub(crate) struct Page {
    pub(crate) uid: String,
    pub(crate) kind: &'static str,
    pub(crate) decl: String,
    pub(crate) docs: String,
    pub(crate) tparams: Vec<String>,
    pub(crate) namespace: String,
    pub(crate) assembly: String,
    /// Base types, root first, without the type itself.
    pub(crate) inherits: Vec<String>,
    pub(crate) implements: Vec<String>,
    pub(crate) members: Vec<Member>,
    pub(crate) links: Links,
}
