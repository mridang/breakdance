//! The signature, generics and extension shapes that a symbol record nests.

use super::symbol::Frag;

/// The signature of a callable: its parameters and its return tokens.
#[derive(Clone, Default)]
pub(crate) struct FnSig {
    /// The parameters in declaration order.
    pub(crate) parameters: Vec<FnParam>,
    /// The tokens of the return type.
    pub(crate) returns: Vec<Frag>,
}

/// One parameter of a callable signature.
#[derive(Clone, Default)]
pub(crate) struct FnParam {
    /// The declaration tokens of the parameter.
    pub(crate) decl: Vec<Frag>,
}

/// The generic parameters and the constraints a symbol declares.
#[derive(Clone, Default)]
pub(crate) struct Generics {
    /// The generic parameters the symbol declares.
    pub(crate) parameters: Vec<GParam>,
    /// The constraints written on them.
    pub(crate) constraints: Vec<GConstraint>,
}

/// One generic parameter: its name, its position and the depth of the scope that declares it.
#[derive(Clone)]
pub(crate) struct GParam {
    /// The parameter name, such as `T`.
    pub(crate) name: String,
    /// The position of the parameter among its siblings.
    pub(crate) index: u64,
    /// The depth of the scope that declares the parameter.
    pub(crate) depth: u64,
}

/// One generic constraint, such as `T: Hashable` or `T == U`.
#[derive(Clone)]
pub(crate) struct GConstraint {
    /// The constraint kind: `conformance`, `superclass` or `sameType`.
    pub(crate) kind: String,
    /// The constrained name.
    pub(crate) lhs: String,
    /// The bound or the type it must equal.
    pub(crate) rhs: String,
}

/// The extension a member belongs to.
#[derive(Clone)]
pub(crate) struct ExtInfo {
    /// The module the extended type lives in.
    pub(crate) module: Option<String>,
    /// The kind of the extended type.
    pub(crate) type_kind: Option<String>,
}
