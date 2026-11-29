//! The signature, generics and extension shapes that a symbol record nests.

use super::symbol::Frag;
use serde::Deserialize;

/// The signature of a callable: its parameters and its return tokens.
#[derive(Deserialize, Clone, Default)]
pub(crate) struct FnSig {
    /// The parameters in declaration order.
    #[serde(default)]
    pub(crate) parameters: Vec<FnParam>,
    /// The tokens of the return type.
    #[serde(default)]
    pub(crate) returns: Vec<Frag>,
}

/// One parameter of a callable signature.
#[derive(Deserialize, Clone, Default)]
pub(crate) struct FnParam {
    /// The declaration tokens of the parameter.
    #[serde(default, rename = "declarationFragments")]
    pub(crate) decl: Vec<Frag>,
}

/// The generic parameters and the constraints a symbol declares.
#[derive(Deserialize, Clone, Default)]
pub(crate) struct Generics {
    /// The generic parameters the symbol declares.
    #[serde(default)]
    pub(crate) parameters: Vec<GParam>,
    /// The constraints written on them.
    #[serde(default)]
    pub(crate) constraints: Vec<GConstraint>,
}

/// One generic parameter.
#[derive(Deserialize, Clone)]
pub(crate) struct GParam {
    /// The parameter name, such as `T`.
    pub(crate) name: String,
}

/// One generic constraint, such as `T: Hashable` or `T == U`.
#[derive(Deserialize, Clone)]
pub(crate) struct GConstraint {
    /// The constraint kind: `conformance`, `superclass` or `sameType`.
    #[serde(default)]
    pub(crate) kind: String,
    /// The constrained name.
    #[serde(default)]
    pub(crate) lhs: String,
    /// The bound or the type it must equal.
    #[serde(default)]
    pub(crate) rhs: String,
}

/// The extension a member belongs to.
#[derive(Deserialize, Clone)]
pub(crate) struct ExtInfo {
    /// The module the extended type lives in.
    #[serde(default, rename = "extendedModule")]
    pub(crate) module: Option<String>,
    /// The kind of the extended type.
    #[serde(default, rename = "typeKind")]
    pub(crate) type_kind: Option<String>,
}
