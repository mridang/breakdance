//! Callable signatures: parameters, return and thrown types.

use super::types::TypeRef;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// The parameters, return type and thrown types of a callable.
pub struct Signature {
    pub params: Vec<Param>,
    pub returns: Option<TypeRef>,
    pub throws: Vec<TypeRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// A parameter of a callable.
pub struct Param {
    pub name: String,
    pub kind: ParamKind,
    pub ty: Option<TypeRef>,
    pub optional: bool,
    pub default: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// How a parameter is passed.
pub enum ParamKind {
    Positional,
    PositionalOnly,
    KeywordOnly,
    /// `*args`, `...rest`, `params`, varargs.
    Variadic,
    /// `**kwargs`.
    KeywordVariadic,
    Block,
    ByRef,
    Out,
}
