//! The kind of an entry the readers produce: a declaration, a member of one, or a library member.

use super::Sig;
use crate::base::html::Entry;

/// The kind of an entry. A declaration is filed under its section; a member under the list of its
/// kind. `Member` is a member page, which only declares the source of a member.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Kind {
    Class,
    Mixin,
    Enum,
    Extension,
    ExtensionType,
    Typedef,
    Constructor,
    Method,
    Getter,
    Setter,
    Field,
    EnumConstant,
    Function,
    Variable,
    #[default]
    Member,
}

impl Kind {
    /// The name the shared entry reports for the kind, and the kind a declaration is dumped as.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Class => "class",
            Self::Mixin => "mixin",
            Self::Enum => "enum",
            Self::Extension => "extension",
            Self::ExtensionType => "extension-type",
            Self::Typedef => "typedef",
            Self::Constructor => "constructor",
            Self::Method => "method",
            Self::Getter => "getter",
            Self::Setter => "setter",
            Self::Field => "field",
            Self::EnumConstant => "constant",
            Self::Function => "function",
            Self::Variable => "variable",
            Self::Member => "member",
        }
    }

    /// The declaration kind a heading names, or `None` for any other word.
    pub(crate) fn declaration(word: &str) -> Option<Self> {
        Some(match word {
            "class" => Self::Class,
            "mixin" => Self::Mixin,
            "enum" => Self::Enum,
            "extension" => Self::Extension,
            "extension-type" => Self::ExtensionType,
            "typedef" => Self::Typedef,
            _ => return None,
        })
    }

    /// An entry of this kind named `name`, with an empty signature.
    pub(crate) fn entry(self, name: &str) -> Entry<Sig> {
        Entry {
            kind: self.name(),
            name: name.to_string(),
            path: name.to_string(),
            labels: vec![],
            bases: vec![],
            sig: Sig::of(self),
            docs: None,
            members: vec![],
        }
    }
}

#[cfg(test)]
#[path = "kind.test.rs"]
mod tests;
