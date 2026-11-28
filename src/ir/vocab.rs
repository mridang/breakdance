//! Normalised vocabulary of the IR. Every value is a closed set of names; the raw word a
//! language used is kept next to it in the tables (see `schema.rs`), never replaced.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Declares a string enum whose serde name, `as_str` and `FromStr` all use the same text.
macro_rules! string_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $( $(#[$vmeta:meta])* $variant:ident = $text:literal ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum $name {
            $(
                $(#[$vmeta])*
                #[serde(rename = $text)]
                $variant,
            )+
        }

        impl $name {
            /// The stored text of the value.
            pub fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $text,)+
                }
            }
        }

        impl FromStr for $name {
            type Err = UnknownWord;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $($text => Ok($name::$variant),)+
                    other => Err(UnknownWord {
                        vocabulary: stringify!($name),
                        word: other.to_string(),
                    }),
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

/// A stored word that is not part of its vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownWord {
    pub vocabulary: &'static str,
    pub word: String,
}

impl fmt::Display for UnknownWord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown {} word {:?}", self.vocabulary, self.word)
    }
}

impl std::error::Error for UnknownWord {}

string_enum! {
    /// SCIP `Kind` names, as written in scip.proto. Static methods are `Method` plus the
    /// `static` modifier, never a kind of their own.
    pub enum SymbolKind {
        Class = "Class",
        Interface = "Interface",
        Trait = "Trait",
        Protocol = "Protocol",
        Struct = "Struct",
        Enum = "Enum",
        EnumMember = "EnumMember",
        Union = "Union",
        Extension = "Extension",
        Mixin = "Mixin",
        TypeAlias = "TypeAlias",
        Field = "Field",
        Property = "Property",
        Getter = "Getter",
        Setter = "Setter",
        Constant = "Constant",
        Variable = "Variable",
        Constructor = "Constructor",
        Method = "Method",
        Function = "Function",
        Macro = "Macro",
        Attribute = "Attribute",
        AssociatedType = "AssociatedType",
        Subscript = "Subscript",
        Delegate = "Delegate",
        Event = "Event",
        Module = "Module",
        Namespace = "Namespace",
        Package = "Package",
        Parameter = "Parameter",
    }
}

string_enum! {
    /// Access level. A symbol whose level the tool does not say keeps NULL, not a value here.
    pub enum Visibility {
        Public = "public",
        Protected = "protected",
        Internal = "internal",
        Private = "private",
    }
}

string_enum! {
    /// How a language says what a symbol's visibility is.
    pub enum VisibilityBasis {
        /// An access keyword or modifier in the source (`public`, `pub(crate)`, `private`).
        Keyword = "keyword",
        /// A naming convention (capital letter in Go, leading underscore in Python and Dart).
        Naming = "naming",
    }
}

string_enum! {
    /// Where a type reference's name is declared. Mirrors `model::Origin` word for word.
    pub enum Origin {
        Internal = "internal",
        External = "external",
        Builtin = "builtin",
        TypeParam = "type_param",
        Unknown = "unknown",
    }
}

string_enum! {
    /// Normalised modifier, one row per modifier on a symbol. Java's `javax.lang.model`
    /// names in lower case, plus the cross-language words the IR needs.
    pub enum Modifier {
        Abstract = "abstract",
        Static = "static",
        Final = "final",
        Sealed = "sealed",
        NonSealed = "non_sealed",
        Default = "default",
        Async = "async",
        Virtual = "virtual",
        Override = "override",
        Readonly = "readonly",
    }
}

string_enum! {
    /// How a parameter receives its argument. Whether it has a default is a separate column.
    pub enum ParamKind {
        PositionalOnly = "positional_only",
        PositionalOrKeyword = "positional_or_keyword",
        KeywordOnly = "keyword_only",
        VarPositional = "var_positional",
        VarKeyword = "var_keyword",
    }
}

string_enum! {
    /// Relation between a symbol and the type it names.
    pub enum RelationKind {
        Extends = "extends",
        Implements = "implements",
        Permits = "permits",
        MixesIn = "mixes_in",
        Embeds = "embeds",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbol_kind_uses_scip_names_and_round_trips() {
        assert_eq!(SymbolKind::EnumMember.as_str(), "EnumMember");
        assert_eq!(SymbolKind::from_str("TypeAlias"), Ok(SymbolKind::TypeAlias));
        let every = [
            SymbolKind::Class,
            SymbolKind::Interface,
            SymbolKind::Trait,
            SymbolKind::Protocol,
            SymbolKind::Struct,
            SymbolKind::Enum,
            SymbolKind::EnumMember,
            SymbolKind::Union,
            SymbolKind::Extension,
            SymbolKind::Mixin,
            SymbolKind::TypeAlias,
            SymbolKind::Field,
            SymbolKind::Property,
            SymbolKind::Getter,
            SymbolKind::Setter,
            SymbolKind::Constant,
            SymbolKind::Variable,
            SymbolKind::Constructor,
            SymbolKind::Method,
            SymbolKind::Function,
            SymbolKind::Macro,
            SymbolKind::Attribute,
            SymbolKind::AssociatedType,
            SymbolKind::Subscript,
            SymbolKind::Delegate,
            SymbolKind::Event,
            SymbolKind::Module,
            SymbolKind::Namespace,
            SymbolKind::Package,
            SymbolKind::Parameter,
        ];
        for kind in every {
            assert_eq!(SymbolKind::from_str(kind.as_str()), Ok(kind));
            let json = serde_json::to_string(&kind).unwrap();
            assert_eq!(json, format!("\"{}\"", kind.as_str()));
        }
    }

    #[test]
    fn static_method_is_not_a_kind() {
        assert!(SymbolKind::from_str("StaticMethod").is_err());
    }

    #[test]
    fn modifiers_and_params_use_lower_snake_names() {
        assert_eq!(Modifier::NonSealed.as_str(), "non_sealed");
        assert_eq!(Modifier::from_str("sealed"), Ok(Modifier::Sealed));
        assert_eq!(ParamKind::VarKeyword.as_str(), "var_keyword");
        assert_eq!(RelationKind::MixesIn.as_str(), "mixes_in");
        assert_eq!(Origin::TypeParam.as_str(), "type_param");
    }

    #[test]
    fn unknown_word_is_an_error_naming_the_vocabulary() {
        let err = Visibility::from_str("package").unwrap_err();
        assert_eq!(err.vocabulary, "Visibility");
        assert_eq!(err.word, "package");
    }
}
