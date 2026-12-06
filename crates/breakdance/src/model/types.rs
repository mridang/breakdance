//! Type references, type parameters and supertypes.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// A generic type parameter with its bounds, variance and default.
pub struct TypeParam {
    pub name: String,
    pub bounds: Vec<TypeRef>,
    pub variance: Option<String>,
    pub default: Option<TypeRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// A supertype relation from a symbol to another type.
pub struct Supertype {
    /// `extends`, `implements`, `conforms`, `includes`, `uses`, ...
    pub relation: String,
    pub ty: TypeRef,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// A type as written, with its origin, its resolved target and its generic arguments.
pub struct TypeRef {
    /// The type as written, normalised only for whitespace.
    pub text: String,
    pub origin: Origin,
    /// `id` of the resolved symbol when known.
    pub target: Option<String>,
    pub args: Vec<TypeRef>,
    pub nullable: Option<bool>,
}

impl TypeRef {
    /// A type reference with only its text known.
    pub fn text(text: impl Into<String>) -> Self {
        TypeRef {
            text: text.into(),
            origin: Origin::Unknown,
            target: None,
            args: vec![],
            nullable: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Where the name of a type reference is declared.
pub enum Origin {
    /// Declared inside the analysed package.
    Internal,
    /// Declared in a dependency.
    External,
    /// Language builtin / standard library.
    Builtin,
    /// A generic type parameter in scope (`T`), not a real type.
    TypeParam,
    Unknown,
}
