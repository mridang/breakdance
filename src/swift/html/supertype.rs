//! One `Conforms To` or `Inherits From` entry of a page: the relationship kind, the link it
//! carries and the text as shown.

use super::url_key::UrlKey;

/// A supertype entry as the page lists it.
pub(super) struct Supertype {
    /// The relationship kind, `conformsTo` or `inheritsFrom`.
    pub(super) relation: &'static str,
    /// The key of the page the entry links to, when it links at all.
    pub(super) link: Option<UrlKey>,
    /// The entry's text as shown.
    pub(super) text: String,
}
