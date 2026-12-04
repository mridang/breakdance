//! Dump records for struct fields, named types and package-level constants and variables.

use super::members::{FuncSpec, NamedSpec};
/// One struct field in a dump, with its type, tag and whether it is embedded.
pub struct FieldSpec {
    pub name: String,
    pub ty: String,
    pub tag: String,
    pub embedded: bool,
    pub visibility: String,
}

/// One named type in a dump: its kind, type parameters, fields, methods and documentation.
pub struct TypeSpec {
    pub name: String,
    pub kind: String,
    pub type_params: Vec<NamedSpec>,
    pub underlying: String,
    pub alias_of: String,
    pub fields: Vec<FieldSpec>,
    pub embeds: Vec<String>,
    pub interface_methods: Vec<FuncSpec>,
    pub methods: Vec<FuncSpec>,
    pub deprecated: String,
    pub doc: String,
    pub visibility: String,
}

/// One constant or variable in a dump, with its type, value and documentation.
pub struct ValueSpec {
    pub name: String,
    pub kind: String,
    pub ty: String,
    pub value: String,
    pub deprecated: String,
    pub doc: String,
    pub visibility: String,
}
