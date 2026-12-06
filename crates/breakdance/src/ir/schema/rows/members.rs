use crate::ir::vocab::{Modifier, RelationKind};

/// A row of `ir_type_param`.
#[derive(Debug, Clone, PartialEq)]
pub struct TypeParamRow {
    pub id: i64,
    pub symbol_id: i64,
    pub position: i64,
    pub name: String,
    pub variance: Option<String>,
    pub default_type_id: Option<i64>,
}

/// A row of `ir_modifier`.
#[derive(Debug, Clone, PartialEq)]
pub struct ModifierRow {
    pub symbol_id: i64,
    pub position: i64,
    pub modifier: Option<Modifier>,
    pub source_keyword: String,
}

/// A row of `ir_relation`.
#[derive(Debug, Clone, PartialEq)]
pub struct RelationRow {
    pub symbol_id: i64,
    pub position: i64,
    pub kind: Option<RelationKind>,
    pub source_relation: String,
    pub type_id: i64,
}

/// A row of `ir_attribute`.
#[derive(Debug, Clone, PartialEq)]
pub struct AttributeRow {
    pub id: i64,
    pub symbol_id: i64,
    pub key: String,
    pub value: String,
}

/// A row of `ir_unresolved`.
#[derive(Debug, Clone, PartialEq)]
pub struct UnresolvedRow {
    pub id: i64,
    pub snapshot_id: i64,
    pub symbol: Option<String>,
    pub reason: String,
}
