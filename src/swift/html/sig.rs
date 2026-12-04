//! What a DocC page gives beyond the shared entry fields: the declaration, the badges and the
//! links.

use serde_json::Value;

/// The Swift signature of one page: its declaration fragments and the facts the symbol graph reads.
#[derive(Default)]
pub(crate) struct SwiftSig {
    /// Canonical names: the module, the breadcrumb, then the title.
    pub(crate) components: Vec<String>,
    /// Lowercase path of the canonical URL (`documentation/` onward), used to match links.
    pub(crate) url: String,
    /// The declaration fragments, with their whitespace as the page wrote it.
    pub(crate) decl: Vec<Value>,
    /// The availability entries: platform versions and an unconditional deprecation badge.
    pub(crate) availability: Vec<Value>,
    /// `requirementOf` or `optionalRequirementOf` when the page carries a requirement badge.
    pub(crate) requirement: Option<&'static str>,
    /// (relationship kind, link to an input page if any, text as shown).
    pub(crate) supers: Vec<(&'static str, Option<String>, String)>,
}
