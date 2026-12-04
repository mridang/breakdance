//! What a DocC page gives beyond the shared entry fields: its canonical path, declaration, badges
//! and supertype links. The kind, name and docs live on the entry itself.

use super::doc_path::DocPath;
use super::requirement::Requirement;
use super::supertype::Supertype;
use super::url_key::UrlKey;
use crate::languages::swift::dump::{Availability, Frag, Generics};

/// The DocC-specific fields of one page.
#[derive(Default)]
pub(crate) struct SwiftSig {
    /// The canonical path: the module, the containers, then the name.
    pub(super) path: DocPath,
    /// The key of the page's canonical URL, used to match links.
    pub(super) url: UrlKey,
    /// The declaration fragments.
    pub(super) decl: Vec<Frag>,
    /// The generic parameters and constraints the declaration writes.
    pub(super) generics: Option<Generics>,
    /// The platform versions the page lists.
    pub(super) platforms: Vec<Availability>,
    /// Whether the page shows an unconditional deprecation badge.
    pub(super) deprecated: bool,
    /// The requirement badge of a protocol member.
    pub(super) requirement: Option<Requirement>,
    /// The `Conforms To` and `Inherits From` entries.
    pub(super) supers: Vec<Supertype>,
}
