//! Dump records for struct fields, named types and package-level constants and variables.

use super::members::{FuncSpec, NamedSpec};
use serde::Deserialize;

/// One struct field in a dump, with its type, tag and whether it is embedded.
#[derive(Deserialize)]
pub struct FieldSpec {
    pub name: String,
    #[serde(rename = "type", default)]
    pub ty: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub embedded: bool,
    #[serde(default)]
    pub visibility: String,
}

/// One named type in a dump: its kind, type parameters, fields, methods and documentation.
#[derive(Deserialize)]
pub struct TypeSpec {
    pub name: String,
    pub kind: String,
    #[serde(rename = "typeParams", default)]
    pub type_params: Vec<NamedSpec>,
    #[serde(default)]
    pub underlying: String,
    #[serde(rename = "aliasOf", default)]
    pub alias_of: String,
    #[serde(default)]
    pub fields: Vec<FieldSpec>,
    #[serde(default)]
    pub embeds: Vec<String>,
    #[serde(rename = "interfaceMethods", default)]
    pub interface_methods: Vec<FuncSpec>,
    #[serde(default)]
    pub methods: Vec<FuncSpec>,
    #[serde(default)]
    pub deprecated: String,
    #[serde(default)]
    pub doc: String,
    #[serde(default)]
    pub visibility: String,
}

/// One constant or variable in a dump, with its type, value and documentation.
#[derive(Deserialize)]
pub struct ValueSpec {
    pub name: String,
    #[serde(default)]
    pub kind: String,
    #[serde(rename = "type", default)]
    pub ty: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub deprecated: String,
    #[serde(default)]
    pub doc: String,
    #[serde(default)]
    pub visibility: String,
}
