//! Dump records for named parameters, function signatures and functions and methods.

use serde::Deserialize;

/// A named parameter, result or type parameter, with its type text.
#[derive(Deserialize, Default)]
pub struct NamedSpec {
    #[serde(default)]
    pub name: String,
    #[serde(rename = "type", default)]
    pub ty: String,
}

/// A function signature in a dump: its type parameters, parameters, results and variadic flag.
#[derive(Deserialize, Default)]
pub struct SignatureSpec {
    #[serde(rename = "typeParams", default)]
    pub type_params: Vec<NamedSpec>,
    #[serde(default)]
    pub params: Vec<NamedSpec>,
    #[serde(default)]
    pub results: Vec<NamedSpec>,
    #[serde(default)]
    pub variadic: bool,
}

/// A function or method in a dump, with its receiver, signature and documentation.
#[derive(Deserialize)]
pub struct FuncSpec {
    pub name: String,
    #[serde(default)]
    pub recv: String,
    #[serde(rename = "ptrRecv", default)]
    pub ptr_recv: bool,
    #[serde(default)]
    pub sig: SignatureSpec,
    #[serde(default)]
    pub deprecated: String,
    #[serde(default)]
    pub doc: String,
    #[serde(default)]
    pub visibility: String,
}
