//! The token class of one declaration fragment: how DocC marks each token of rendered code.

use crate::languages::swift::dump::Frag;

/// The class of a declaration token.
#[derive(Clone, Copy)]
pub(super) enum FragmentKind {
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
    /// The kind for a DocC token class, or `None` for an element that is not a token. A class
    /// starting with `token-` that is not a known one is plain text.
    pub(super) fn of_class(class: &str) -> Option<Self> {
        let known = class.split_whitespace().find_map(|c| match c {
            "token-keyword" => Some(Self::Keyword),
            "token-identifier" => Some(Self::Identifier),
            "token-externalParam" => Some(Self::ExternalParam),
            "token-internalParam" => Some(Self::InternalParam),
            "token-genericParameter" => Some(Self::GenericParameter),
            "token-attribute" => Some(Self::Attribute),
            "type-identifier-link" | "token-typeIdentifier" => Some(Self::TypeIdentifier),
            _ => None,
        });
        known.or_else(|| class.contains("token-").then_some(Self::Text))
    }

    /// The symbol-graph name of the kind.
    pub(super) fn name(self) -> &'static str {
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

    /// The declaration token of this kind with the spelling, or `None` for an empty spelling.
    pub(super) fn fragment(self, spelling: &str) -> Option<Frag> {
        (!spelling.is_empty()).then(|| Frag {
            kind: self.name().into(),
            spelling: spelling.into(),
            precise: None,
        })
    }
}
