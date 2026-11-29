use crate::ir::vocab::{Origin, ParamKind, SymbolKind, Visibility, VisibilityBasis};

/// A row of `ir_snapshot`.
#[derive(Debug, Clone, PartialEq)]
pub struct SnapshotRow {
    pub id: i64,
    pub language: String,
    pub package: String,
    pub tool: String,
    pub tool_version: Option<String>,
    pub format_version: Option<String>,
    pub schema_version: i64,
}

/// A row of `ir_symbol`.
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolRow {
    pub id: i64,
    pub snapshot_id: i64,
    pub kind: Option<SymbolKind>,
    pub source_kind: String,
    pub visibility: Option<Visibility>,
    pub source_visibility: String,
    pub visibility_basis: Option<VisibilityBasis>,
    pub parent_id: Option<i64>,
    pub parent_name: Option<String>,
    pub name: String,
    pub qualified_name: String,
    pub file: Option<String>,
    pub line: Option<i64>,
    pub type_id: Option<i64>,
    pub value: Option<String>,
    pub docs: Option<String>,
    pub internal: bool,
    pub deprecated: bool,
    pub deprecation_message: Option<String>,
    pub deprecation_since: Option<String>,
    pub deprecation_for_removal: bool,
}

/// A row of `ir_type`: one type reference as written.
#[derive(Debug, Clone, PartialEq)]
pub struct TypeRow {
    pub id: i64,
    pub text: String,
    pub origin: Origin,
    pub target_name: Option<String>,
    pub target_id: Option<i64>,
    pub nullable: Option<bool>,
}

/// A row of `ir_signature`: one per callable that has a signature.
#[derive(Debug, Clone, PartialEq)]
pub struct SignatureRow {
    pub returns_type_id: Option<i64>,
}

/// A row of `ir_param`.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamRow {
    pub symbol_id: i64,
    pub position: i64,
    pub name: String,
    pub source_kind: String,
    pub param_kind: Option<ParamKind>,
    pub type_id: Option<i64>,
    pub optional: bool,
    pub default_text: Option<String>,
}
