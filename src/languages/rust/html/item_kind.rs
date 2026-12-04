//! The item pages the reader handles, by the body-class word rustdoc gives each one.

use crate::model::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ItemKind {
    Struct,
    Enum,
    Union,
    Trait,
    TraitAlias,
    Function,
    Type,
    Constant,
    Static,
    Macro,
}

impl ItemKind {
    /// The item kind a body-class word names; none for pages the reader does not handle.
    pub(crate) fn of(word: &str) -> Option<Self> {
        Some(match word {
            "struct" => Self::Struct,
            "enum" => Self::Enum,
            "union" => Self::Union,
            "trait" => Self::Trait,
            "traitalias" => Self::TraitAlias,
            "fn" => Self::Function,
            "type" => Self::Type,
            "constant" => Self::Constant,
            "static" => Self::Static,
            "macro" | "derive" | "attr" => Self::Macro,
            _ => return None,
        })
    }

    /// The keyword a declaration spells before the name (a trait alias is declared as a trait).
    pub(crate) fn keyword(self) -> &'static str {
        match self {
            Self::Struct => "struct",
            Self::Enum => "enum",
            Self::Union => "union",
            Self::Trait | Self::TraitAlias => "trait",
            Self::Type => "type",
            Self::Function => "fn",
            Self::Constant => "const",
            Self::Static => "static",
            Self::Macro => "macro",
        }
    }

    /// The symbol kind the item becomes.
    pub(crate) fn kind(self) -> Kind {
        match self {
            Self::Struct => Kind::Struct,
            Self::Enum => Kind::Enum,
            Self::Union => Kind::Union,
            Self::Trait | Self::TraitAlias => Kind::Trait,
            Self::Type => Kind::TypeAlias,
            Self::Constant => Kind::Constant,
            Self::Static => Kind::Variable,
            Self::Function => Kind::Function,
            Self::Macro => Kind::Macro,
        }
    }
}
