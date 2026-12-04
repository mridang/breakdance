//! What a DocC page gives beyond the shared entry fields: the declaration, the badges and the
//! links. The kind, name, path, labels and supertype text live on the entry itself.

use serde_json::{Value, json};

/// The token class of one declaration fragment.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum FragmentKind {
    Keyword,
    Identifier,
    ExternalParam,
    InternalParam,
    GenericParameter,
    Attribute,
    TypeIdentifier,
    Text,
}

impl FragmentKind {
    /// The symbol-graph name of the fragment kind.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Keyword => "keyword",
            Self::Identifier => "identifier",
            Self::ExternalParam => "externalParam",
            Self::InternalParam => "internalParam",
            Self::GenericParameter => "genericParameter",
            Self::Attribute => "attribute",
            Self::TypeIdentifier => "typeIdentifier",
            Self::Text => "text",
        }
    }
}

/// One declaration fragment: its token class and its spelling, whitespace as the page wrote it.
pub(crate) struct Fragment {
    pub(crate) kind: FragmentKind,
    pub(crate) spelling: String,
}

impl Fragment {
    /// The symbol-graph record of the fragment.
    pub(crate) fn to_json(&self) -> Value {
        json!({"kind": self.kind.name(), "spelling": self.spelling})
    }
}

/// A platform and the version a symbol was introduced in.
pub(crate) struct Platform {
    pub(crate) domain: String,
    pub(crate) major: u64,
    pub(crate) minor: u64,
}

/// Whether a protocol member must be implemented.
#[derive(Clone, Copy)]
pub(crate) enum Requirement {
    Required,
    Optional,
}

impl Requirement {
    /// The relationship kind the requirement is recorded as.
    pub(crate) fn relationship(self) -> &'static str {
        match self {
            Self::Required => "requirementOf",
            Self::Optional => "optionalRequirementOf",
        }
    }
}

/// A supertype link: the relationship kind and the input page it names, if any. The text as shown
/// is the entry's matching base.
pub(crate) struct Supertype {
    pub(crate) kind: &'static str,
    pub(crate) link: Option<String>,
}

/// The DocC-specific fields of one page.
#[derive(Default)]
pub(crate) struct SwiftSig {
    /// Lowercase path of the canonical URL (`documentation/` onward), used to match links.
    pub(crate) url: String,
    /// The declaration fragments.
    pub(crate) decl: Vec<Fragment>,
    /// The platform versions the page lists.
    pub(crate) platforms: Vec<Platform>,
    /// Whether the page shows an unconditional deprecation badge.
    pub(crate) deprecated: bool,
    /// The requirement badge of a protocol member.
    pub(crate) requirement: Option<Requirement>,
    /// The supertype links, parallel to the entry's bases.
    pub(crate) supers: Vec<Supertype>,
}
