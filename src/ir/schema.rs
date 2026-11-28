//! Tables of the normalised IR (`ir_` prefix), kept in the same SQLite file as the store but
//! separate from it. Every normalised column sits next to the raw word it was derived from
//! (`kind` / `source_kind`, `visibility` / `source_visibility`, `modifier` / `source_keyword`,
//! `param_kind` / `source_kind`), so a snapshot can be read back exactly as it was written.
//! Every type reference is a row of `ir_type` with its arguments in `ir_type_arg`; the holders
//! (symbol, parameter, return, throws, bound, supertype) point at it. Typed row structs read the
//! rows back.

use super::vocab::{
    Modifier, Origin, ParamKind, RelationKind, SymbolKind, Visibility, VisibilityBasis,
};
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::{Connection, Row};
use sea_query::{
    ColumnDef, Expr, ExprTrait, ForeignKey, ForeignKeyCreateStatement, Iden, Index,
    IndexCreateStatement, Order, Query, Table,
};
use std::str::FromStr;

#[derive(Iden, Clone, Copy)]
pub enum IrSnapshot {
    Table,
    Id,
    Language,
    Package,
    Tool,
    ToolVersion,
    FormatVersion,
    SchemaVersion,
}

#[derive(Iden, Clone, Copy)]
pub enum IrSymbol {
    Table,
    Id,
    SnapshotId,
    Kind,
    SourceKind,
    Visibility,
    SourceVisibility,
    VisibilityBasis,
    ParentId,
    ParentName,
    Name,
    QualifiedName,
    File,
    Line,
    TypeId,
    Value,
    Docs,
    Internal,
    Deprecated,
    DeprecationMessage,
    DeprecationSince,
    DeprecationForRemoval,
}

#[derive(Iden, Clone, Copy)]
pub enum IrType {
    Table,
    Id,
    Text,
    Origin,
    TargetName,
    TargetId,
    Nullable,
}

#[derive(Iden, Clone, Copy)]
pub enum IrTypeArg {
    Table,
    TypeId,
    Position,
    ArgId,
}

#[derive(Iden, Clone, Copy)]
pub enum IrSignature {
    Table,
    SymbolId,
    ReturnsTypeId,
}

#[derive(Iden, Clone, Copy)]
pub enum IrParam {
    Table,
    SymbolId,
    Position,
    Name,
    SourceKind,
    ParamKind,
    TypeId,
    Optional,
    DefaultText,
}

#[derive(Iden, Clone, Copy)]
pub enum IrThrows {
    Table,
    SymbolId,
    Position,
    TypeId,
}

#[derive(Iden, Clone, Copy)]
pub enum IrTypeParam {
    Table,
    Id,
    SymbolId,
    Position,
    Name,
    Variance,
    DefaultTypeId,
}

#[derive(Iden, Clone, Copy)]
pub enum IrTypeParamBound {
    Table,
    TypeParamId,
    Position,
    TypeId,
}

#[derive(Iden, Clone, Copy)]
pub enum IrModifier {
    Table,
    SymbolId,
    Position,
    Modifier,
    SourceKeyword,
}

#[derive(Iden, Clone, Copy)]
pub enum IrRelation {
    Table,
    SymbolId,
    Position,
    Kind,
    SourceRelation,
    TypeId,
}

#[derive(Iden, Clone, Copy)]
pub enum IrAttribute {
    Table,
    Id,
    SymbolId,
    Key,
    Value,
}

#[derive(Iden, Clone, Copy)]
pub enum IrUnresolved {
    Table,
    Id,
    SnapshotId,
    Symbol,
    Reason,
}

/// Index names.
#[derive(Iden, Clone, Copy)]
enum Idx {
    #[iden = "ir_symbol_snapshot_qualified_name"]
    SymbolQualifiedName,
    #[iden = "ir_symbol_snapshot_visibility"]
    SymbolVisibility,
    #[iden = "ir_symbol_parent"]
    SymbolParent,
    #[iden = "ir_type_target"]
    TypeTarget,
    #[iden = "ir_attribute_symbol"]
    AttributeSymbol,
}

/// Every column of `ir_symbol`, in the order `SymbolRow::from_row` reads them by name.
pub const SYMBOL_COLUMNS: [IrSymbol; 21] = [
    IrSymbol::Id,
    IrSymbol::SnapshotId,
    IrSymbol::Kind,
    IrSymbol::SourceKind,
    IrSymbol::Visibility,
    IrSymbol::SourceVisibility,
    IrSymbol::VisibilityBasis,
    IrSymbol::ParentId,
    IrSymbol::ParentName,
    IrSymbol::Name,
    IrSymbol::QualifiedName,
    IrSymbol::File,
    IrSymbol::Line,
    IrSymbol::TypeId,
    IrSymbol::Value,
    IrSymbol::Docs,
    IrSymbol::Internal,
    IrSymbol::Deprecated,
    IrSymbol::DeprecationMessage,
    IrSymbol::DeprecationSince,
    IrSymbol::DeprecationForRemoval,
];

fn fk<T: Iden + 'static, C: Iden + 'static>(
    table: T,
    col: C,
    to_table: impl Iden + 'static,
    to_col: impl Iden + 'static,
) -> ForeignKeyCreateStatement {
    ForeignKey::create()
        .from(table, col)
        .to(to_table, to_col)
        .to_owned()
}

fn flag<C: Iden + Copy + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col)
        .boolean()
        .not_null()
        .check(Expr::col(col).is_in([0, 1]))
        .to_owned()
}

fn opt_flag<C: Iden + Copy + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col)
        .boolean()
        .check(Expr::col(col).is_in([0, 1]))
        .to_owned()
}

fn int<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).integer().not_null().to_owned()
}

fn opt_int<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).integer().to_owned()
}

fn text<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).text().not_null().to_owned()
}

fn opt_text<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).text().to_owned()
}

/// An `INTEGER PRIMARY KEY AUTOINCREMENT` column.
fn serial<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col)
        .integer()
        .not_null()
        .auto_increment()
        .primary_key()
        .to_owned()
}

fn index(
    name: Idx,
    table: impl Iden + 'static,
    cols: &[&dyn Fn(&mut IndexCreateStatement)],
) -> IndexCreateStatement {
    let mut stmt = Index::create()
        .if_not_exists()
        .name(name.to_string())
        .table(table)
        .to_owned();
    for col in cols {
        col(&mut stmt);
    }
    stmt
}

/// Creates every `ir_` table and index (idempotent). Migration 1 runs this.
pub fn create(conn: &Connection) -> rusqlite::Result<()> {
    let snapshot = Table::create()
        .table(IrSnapshot::Table)
        .if_not_exists()
        .col(serial(IrSnapshot::Id))
        .col(text(IrSnapshot::Language))
        .col(text(IrSnapshot::Package))
        .col(text(IrSnapshot::Tool))
        .col(opt_text(IrSnapshot::ToolVersion))
        .col(opt_text(IrSnapshot::FormatVersion))
        .col(int(IrSnapshot::SchemaVersion))
        .to_owned();

    let ty = Table::create()
        .table(IrType::Table)
        .if_not_exists()
        .col(serial(IrType::Id))
        .col(text(IrType::Text))
        .col(text(IrType::Origin))
        .col(opt_text(IrType::TargetName))
        .col(opt_int(IrType::TargetId))
        .col(opt_flag(IrType::Nullable))
        .foreign_key(&mut fk(
            IrType::Table,
            IrType::TargetId,
            IrSymbol::Table,
            IrSymbol::Id,
        ))
        .to_owned();

    let type_arg = Table::create()
        .table(IrTypeArg::Table)
        .if_not_exists()
        .col(int(IrTypeArg::TypeId))
        .col(int(IrTypeArg::Position))
        .col(int(IrTypeArg::ArgId))
        .primary_key(
            Index::create()
                .col(IrTypeArg::TypeId)
                .col(IrTypeArg::Position),
        )
        .foreign_key(&mut fk(
            IrTypeArg::Table,
            IrTypeArg::TypeId,
            IrType::Table,
            IrType::Id,
        ))
        .foreign_key(&mut fk(
            IrTypeArg::Table,
            IrTypeArg::ArgId,
            IrType::Table,
            IrType::Id,
        ))
        .to_owned();

    let symbol = Table::create()
        .table(IrSymbol::Table)
        .if_not_exists()
        .col(serial(IrSymbol::Id))
        .col(int(IrSymbol::SnapshotId))
        .col(opt_text(IrSymbol::Kind))
        .col(text(IrSymbol::SourceKind))
        .col(opt_text(IrSymbol::Visibility))
        .col(text(IrSymbol::SourceVisibility))
        .col(opt_text(IrSymbol::VisibilityBasis))
        .col(opt_int(IrSymbol::ParentId))
        .col(opt_text(IrSymbol::ParentName))
        .col(text(IrSymbol::Name))
        .col(text(IrSymbol::QualifiedName))
        .col(opt_text(IrSymbol::File))
        .col(opt_int(IrSymbol::Line))
        .col(opt_int(IrSymbol::TypeId))
        .col(opt_text(IrSymbol::Value))
        .col(opt_text(IrSymbol::Docs))
        .col(flag(IrSymbol::Internal))
        .col(flag(IrSymbol::Deprecated))
        .col(opt_text(IrSymbol::DeprecationMessage))
        .col(opt_text(IrSymbol::DeprecationSince))
        .col(flag(IrSymbol::DeprecationForRemoval))
        .foreign_key(&mut fk(
            IrSymbol::Table,
            IrSymbol::SnapshotId,
            IrSnapshot::Table,
            IrSnapshot::Id,
        ))
        .foreign_key(&mut fk(
            IrSymbol::Table,
            IrSymbol::ParentId,
            IrSymbol::Table,
            IrSymbol::Id,
        ))
        .foreign_key(&mut fk(
            IrSymbol::Table,
            IrSymbol::TypeId,
            IrType::Table,
            IrType::Id,
        ))
        .to_owned();

    let signature = Table::create()
        .table(IrSignature::Table)
        .if_not_exists()
        .col(int(IrSignature::SymbolId).primary_key())
        .col(opt_int(IrSignature::ReturnsTypeId))
        .foreign_key(&mut fk(
            IrSignature::Table,
            IrSignature::SymbolId,
            IrSymbol::Table,
            IrSymbol::Id,
        ))
        .foreign_key(&mut fk(
            IrSignature::Table,
            IrSignature::ReturnsTypeId,
            IrType::Table,
            IrType::Id,
        ))
        .to_owned();

    let param = Table::create()
        .table(IrParam::Table)
        .if_not_exists()
        .col(int(IrParam::SymbolId))
        .col(int(IrParam::Position))
        .col(text(IrParam::Name))
        .col(text(IrParam::SourceKind))
        .col(opt_text(IrParam::ParamKind))
        .col(opt_int(IrParam::TypeId))
        .col(flag(IrParam::Optional))
        .col(opt_text(IrParam::DefaultText))
        .primary_key(
            Index::create()
                .col(IrParam::SymbolId)
                .col(IrParam::Position),
        )
        .foreign_key(&mut fk(
            IrParam::Table,
            IrParam::SymbolId,
            IrSymbol::Table,
            IrSymbol::Id,
        ))
        .foreign_key(&mut fk(
            IrParam::Table,
            IrParam::TypeId,
            IrType::Table,
            IrType::Id,
        ))
        .to_owned();

    let throws = Table::create()
        .table(IrThrows::Table)
        .if_not_exists()
        .col(int(IrThrows::SymbolId))
        .col(int(IrThrows::Position))
        .col(int(IrThrows::TypeId))
        .primary_key(
            Index::create()
                .col(IrThrows::SymbolId)
                .col(IrThrows::Position),
        )
        .foreign_key(&mut fk(
            IrThrows::Table,
            IrThrows::SymbolId,
            IrSymbol::Table,
            IrSymbol::Id,
        ))
        .foreign_key(&mut fk(
            IrThrows::Table,
            IrThrows::TypeId,
            IrType::Table,
            IrType::Id,
        ))
        .to_owned();

    let type_param = Table::create()
        .table(IrTypeParam::Table)
        .if_not_exists()
        .col(serial(IrTypeParam::Id))
        .col(int(IrTypeParam::SymbolId))
        .col(int(IrTypeParam::Position))
        .col(text(IrTypeParam::Name))
        .col(opt_text(IrTypeParam::Variance))
        .col(opt_int(IrTypeParam::DefaultTypeId))
        .foreign_key(&mut fk(
            IrTypeParam::Table,
            IrTypeParam::SymbolId,
            IrSymbol::Table,
            IrSymbol::Id,
        ))
        .foreign_key(&mut fk(
            IrTypeParam::Table,
            IrTypeParam::DefaultTypeId,
            IrType::Table,
            IrType::Id,
        ))
        .to_owned();

    let bound = Table::create()
        .table(IrTypeParamBound::Table)
        .if_not_exists()
        .col(int(IrTypeParamBound::TypeParamId))
        .col(int(IrTypeParamBound::Position))
        .col(int(IrTypeParamBound::TypeId))
        .primary_key(
            Index::create()
                .col(IrTypeParamBound::TypeParamId)
                .col(IrTypeParamBound::Position),
        )
        .foreign_key(&mut fk(
            IrTypeParamBound::Table,
            IrTypeParamBound::TypeParamId,
            IrTypeParam::Table,
            IrTypeParam::Id,
        ))
        .foreign_key(&mut fk(
            IrTypeParamBound::Table,
            IrTypeParamBound::TypeId,
            IrType::Table,
            IrType::Id,
        ))
        .to_owned();

    let modifier = Table::create()
        .table(IrModifier::Table)
        .if_not_exists()
        .col(int(IrModifier::SymbolId))
        .col(int(IrModifier::Position))
        .col(opt_text(IrModifier::Modifier))
        .col(text(IrModifier::SourceKeyword))
        .primary_key(
            Index::create()
                .col(IrModifier::SymbolId)
                .col(IrModifier::Position),
        )
        .foreign_key(&mut fk(
            IrModifier::Table,
            IrModifier::SymbolId,
            IrSymbol::Table,
            IrSymbol::Id,
        ))
        .to_owned();

    let relation = Table::create()
        .table(IrRelation::Table)
        .if_not_exists()
        .col(int(IrRelation::SymbolId))
        .col(int(IrRelation::Position))
        .col(opt_text(IrRelation::Kind))
        .col(text(IrRelation::SourceRelation))
        .col(int(IrRelation::TypeId))
        .primary_key(
            Index::create()
                .col(IrRelation::SymbolId)
                .col(IrRelation::Position),
        )
        .foreign_key(&mut fk(
            IrRelation::Table,
            IrRelation::SymbolId,
            IrSymbol::Table,
            IrSymbol::Id,
        ))
        .foreign_key(&mut fk(
            IrRelation::Table,
            IrRelation::TypeId,
            IrType::Table,
            IrType::Id,
        ))
        .to_owned();

    let attribute = Table::create()
        .table(IrAttribute::Table)
        .if_not_exists()
        .col(serial(IrAttribute::Id))
        .col(int(IrAttribute::SymbolId))
        .col(text(IrAttribute::Key))
        .col(text(IrAttribute::Value))
        .foreign_key(&mut fk(
            IrAttribute::Table,
            IrAttribute::SymbolId,
            IrSymbol::Table,
            IrSymbol::Id,
        ))
        .to_owned();

    let unresolved = Table::create()
        .table(IrUnresolved::Table)
        .if_not_exists()
        .col(serial(IrUnresolved::Id))
        .col(int(IrUnresolved::SnapshotId))
        .col(opt_text(IrUnresolved::Symbol))
        .col(text(IrUnresolved::Reason))
        .foreign_key(&mut fk(
            IrUnresolved::Table,
            IrUnresolved::SnapshotId,
            IrSnapshot::Table,
            IrSnapshot::Id,
        ))
        .to_owned();

    // The breakage rules look symbols up by (snapshot, qualified name) and by (snapshot,
    // visibility); the parent, type-target and attribute indexes serve the tree and type walks.
    let indexes = [
        index(
            Idx::SymbolQualifiedName,
            IrSymbol::Table,
            &[
                &|i| {
                    i.col(IrSymbol::SnapshotId);
                },
                &|i| {
                    i.col(IrSymbol::QualifiedName);
                },
            ],
        ),
        index(
            Idx::SymbolVisibility,
            IrSymbol::Table,
            &[
                &|i| {
                    i.col(IrSymbol::SnapshotId);
                },
                &|i| {
                    i.col(IrSymbol::Visibility);
                },
            ],
        ),
        index(
            Idx::SymbolParent,
            IrSymbol::Table,
            &[&|i| {
                i.col(IrSymbol::ParentId);
            }],
        ),
        index(
            Idx::TypeTarget,
            IrType::Table,
            &[&|i| {
                i.col(IrType::TargetId);
            }],
        ),
        index(
            Idx::AttributeSymbol,
            IrAttribute::Table,
            &[&|i| {
                i.col(IrAttribute::SymbolId);
            }],
        ),
    ];

    for table in [
        &snapshot,
        &ty,
        &type_arg,
        &symbol,
        &signature,
        &param,
        &throws,
        &type_param,
        &bound,
        &modifier,
        &relation,
        &attribute,
        &unresolved,
    ] {
        db::create(conn, table)?;
    }
    for idx in &indexes {
        db::create(conn, idx)?;
    }
    Ok(())
}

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

/// Reads an optional stored word into its vocabulary type.
fn word_opt<T: FromStr>(row: &Row<'_>, col: &str) -> rusqlite::Result<Option<T>>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    match row.get::<_, Option<String>>(col)? {
        None => Ok(None),
        Some(text) => text.parse::<T>().map(Some).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
        }),
    }
}

/// Reads a stored word into its vocabulary type.
fn word<T: FromStr>(row: &Row<'_>, col: &str) -> rusqlite::Result<T>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    row.get::<_, String>(col)?.parse::<T>().map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    })
}

impl SymbolRow {
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(SymbolRow {
            id: row.get("id")?,
            snapshot_id: row.get("snapshot_id")?,
            kind: word_opt(row, "kind")?,
            source_kind: row.get("source_kind")?,
            visibility: word_opt(row, "visibility")?,
            source_visibility: row.get("source_visibility")?,
            visibility_basis: word_opt(row, "visibility_basis")?,
            parent_id: row.get("parent_id")?,
            parent_name: row.get("parent_name")?,
            name: row.get("name")?,
            qualified_name: row.get("qualified_name")?,
            file: row.get("file")?,
            line: row.get("line")?,
            type_id: row.get("type_id")?,
            value: row.get("value")?,
            docs: row.get("docs")?,
            internal: row.get("internal")?,
            deprecated: row.get("deprecated")?,
            deprecation_message: row.get("deprecation_message")?,
            deprecation_since: row.get("deprecation_since")?,
            deprecation_for_removal: row.get("deprecation_for_removal")?,
        })
    }
}

/// Every symbol of a snapshot, in insertion order.
pub fn symbols_of(conn: &Connection, snapshot_id: i64) -> Result<Vec<SymbolRow>> {
    let mut q = Query::select();
    q.columns(SYMBOL_COLUMNS)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot_id))
        .order_by(IrSymbol::Id, Order::Asc);
    db::fetch(conn, &q, SymbolRow::from_row).context("reading ir_symbol")
}

/// The snapshot header row.
pub fn snapshot(conn: &Connection, snapshot_id: i64) -> Result<Option<SnapshotRow>> {
    let mut q = Query::select();
    q.columns([
        IrSnapshot::Id,
        IrSnapshot::Language,
        IrSnapshot::Package,
        IrSnapshot::Tool,
        IrSnapshot::ToolVersion,
        IrSnapshot::FormatVersion,
        IrSnapshot::SchemaVersion,
    ])
    .from(IrSnapshot::Table)
    .and_where(Expr::col(IrSnapshot::Id).eq(snapshot_id));
    db::fetch_one(conn, &q, |row| {
        Ok(SnapshotRow {
            id: row.get("id")?,
            language: row.get("language")?,
            package: row.get("package")?,
            tool: row.get("tool")?,
            tool_version: row.get("tool_version")?,
            format_version: row.get("format_version")?,
            schema_version: row.get("schema_version")?,
        })
    })
    .context("reading ir_snapshot")
}

/// The unresolved entries of a snapshot, in insertion order.
pub fn unresolved_of(conn: &Connection, snapshot_id: i64) -> Result<Vec<UnresolvedRow>> {
    let mut q = Query::select();
    q.columns([
        IrUnresolved::Id,
        IrUnresolved::SnapshotId,
        IrUnresolved::Symbol,
        IrUnresolved::Reason,
    ])
    .from(IrUnresolved::Table)
    .and_where(Expr::col(IrUnresolved::SnapshotId).eq(snapshot_id))
    .order_by(IrUnresolved::Id, Order::Asc);
    db::fetch(conn, &q, |row| {
        Ok(UnresolvedRow {
            id: row.get("id")?,
            snapshot_id: row.get("snapshot_id")?,
            symbol: row.get("symbol")?,
            reason: row.get("reason")?,
        })
    })
    .context("reading ir_unresolved")
}

/// One type reference by id.
pub fn type_row(conn: &Connection, type_id: i64) -> Result<TypeRow> {
    let mut q = Query::select();
    q.columns([
        IrType::Id,
        IrType::Text,
        IrType::Origin,
        IrType::TargetName,
        IrType::TargetId,
        IrType::Nullable,
    ])
    .from(IrType::Table)
    .and_where(Expr::col(IrType::Id).eq(type_id));
    db::fetch_one(conn, &q, |row| {
        Ok(TypeRow {
            id: row.get("id")?,
            text: row.get("text")?,
            origin: word(row, "origin")?,
            target_name: row.get("target_name")?,
            target_id: row.get("target_id")?,
            nullable: row.get("nullable")?,
        })
    })
    .context("reading ir_type")?
    .with_context(|| format!("no ir_type row {type_id}"))
}

/// The argument type ids of one type reference, in position order.
pub fn type_args_of(conn: &Connection, type_id: i64) -> Result<Vec<i64>> {
    let mut q = Query::select();
    q.column(IrTypeArg::ArgId)
        .from(IrTypeArg::Table)
        .and_where(Expr::col(IrTypeArg::TypeId).eq(type_id))
        .order_by(IrTypeArg::Position, Order::Asc);
    db::fetch(conn, &q, |row| row.get(0)).context("reading ir_type_arg")
}

/// The signature row of one symbol, when it has one.
pub fn signature_of(conn: &Connection, symbol_id: i64) -> Result<Option<SignatureRow>> {
    let mut q = Query::select();
    q.column(IrSignature::ReturnsTypeId)
        .from(IrSignature::Table)
        .and_where(Expr::col(IrSignature::SymbolId).eq(symbol_id));
    db::fetch_one(conn, &q, |row| {
        Ok(SignatureRow {
            returns_type_id: row.get(0)?,
        })
    })
    .context("reading ir_signature")
}

/// Parameters of one symbol, in position order.
pub fn params_of(conn: &Connection, symbol_id: i64) -> Result<Vec<ParamRow>> {
    let mut q = Query::select();
    q.columns([
        IrParam::SymbolId,
        IrParam::Position,
        IrParam::Name,
        IrParam::SourceKind,
        IrParam::ParamKind,
        IrParam::TypeId,
        IrParam::Optional,
        IrParam::DefaultText,
    ])
    .from(IrParam::Table)
    .and_where(Expr::col(IrParam::SymbolId).eq(symbol_id))
    .order_by(IrParam::Position, Order::Asc);
    db::fetch(conn, &q, |row| {
        Ok(ParamRow {
            symbol_id: row.get("symbol_id")?,
            position: row.get("position")?,
            name: row.get("name")?,
            source_kind: row.get("source_kind")?,
            param_kind: word_opt(row, "param_kind")?,
            type_id: row.get("type_id")?,
            optional: row.get("optional")?,
            default_text: row.get("default_text")?,
        })
    })
    .context("reading ir_param")
}

/// Type ids of the exceptions one symbol throws, in position order.
pub fn throws_of(conn: &Connection, symbol_id: i64) -> Result<Vec<i64>> {
    let mut q = Query::select();
    q.column(IrThrows::TypeId)
        .from(IrThrows::Table)
        .and_where(Expr::col(IrThrows::SymbolId).eq(symbol_id))
        .order_by(IrThrows::Position, Order::Asc);
    db::fetch(conn, &q, |row| row.get(0)).context("reading ir_throws")
}

/// Type parameters of one symbol, in position order.
pub fn type_params_of(conn: &Connection, symbol_id: i64) -> Result<Vec<TypeParamRow>> {
    let mut q = Query::select();
    q.columns([
        IrTypeParam::Id,
        IrTypeParam::SymbolId,
        IrTypeParam::Position,
        IrTypeParam::Name,
        IrTypeParam::Variance,
        IrTypeParam::DefaultTypeId,
    ])
    .from(IrTypeParam::Table)
    .and_where(Expr::col(IrTypeParam::SymbolId).eq(symbol_id))
    .order_by(IrTypeParam::Position, Order::Asc);
    db::fetch(conn, &q, |row| {
        Ok(TypeParamRow {
            id: row.get("id")?,
            symbol_id: row.get("symbol_id")?,
            position: row.get("position")?,
            name: row.get("name")?,
            variance: row.get("variance")?,
            default_type_id: row.get("default_type_id")?,
        })
    })
    .context("reading ir_type_param")
}

/// Bound type ids of one type parameter, in position order.
pub fn bounds_of(conn: &Connection, type_param_id: i64) -> Result<Vec<i64>> {
    let mut q = Query::select();
    q.column(IrTypeParamBound::TypeId)
        .from(IrTypeParamBound::Table)
        .and_where(Expr::col(IrTypeParamBound::TypeParamId).eq(type_param_id))
        .order_by(IrTypeParamBound::Position, Order::Asc);
    db::fetch(conn, &q, |row| row.get(0)).context("reading ir_type_param_bound")
}

/// Modifiers of one symbol, in position order.
pub fn modifiers_of(conn: &Connection, symbol_id: i64) -> Result<Vec<ModifierRow>> {
    let mut q = Query::select();
    q.columns([
        IrModifier::SymbolId,
        IrModifier::Position,
        IrModifier::Modifier,
        IrModifier::SourceKeyword,
    ])
    .from(IrModifier::Table)
    .and_where(Expr::col(IrModifier::SymbolId).eq(symbol_id))
    .order_by(IrModifier::Position, Order::Asc);
    db::fetch(conn, &q, |row| {
        Ok(ModifierRow {
            symbol_id: row.get("symbol_id")?,
            position: row.get("position")?,
            modifier: word_opt(row, "modifier")?,
            source_keyword: row.get("source_keyword")?,
        })
    })
    .context("reading ir_modifier")
}

/// Relations of one symbol, in position order.
pub fn relations_of(conn: &Connection, symbol_id: i64) -> Result<Vec<RelationRow>> {
    let mut q = Query::select();
    q.columns([
        IrRelation::SymbolId,
        IrRelation::Position,
        IrRelation::Kind,
        IrRelation::SourceRelation,
        IrRelation::TypeId,
    ])
    .from(IrRelation::Table)
    .and_where(Expr::col(IrRelation::SymbolId).eq(symbol_id))
    .order_by(IrRelation::Position, Order::Asc);
    db::fetch(conn, &q, |row| {
        Ok(RelationRow {
            symbol_id: row.get("symbol_id")?,
            position: row.get("position")?,
            kind: word_opt(row, "kind")?,
            source_relation: row.get("source_relation")?,
            type_id: row.get("type_id")?,
        })
    })
    .context("reading ir_relation")
}

/// Attributes of one symbol (annotations and the adapter's `ext` map), in insertion order.
pub fn attributes_of(conn: &Connection, symbol_id: i64) -> Result<Vec<AttributeRow>> {
    let mut q = Query::select();
    q.columns([
        IrAttribute::Id,
        IrAttribute::SymbolId,
        IrAttribute::Key,
        IrAttribute::Value,
    ])
    .from(IrAttribute::Table)
    .and_where(Expr::col(IrAttribute::SymbolId).eq(symbol_id))
    .order_by(IrAttribute::Id, Order::Asc);
    db::fetch(conn, &q, |row| {
        Ok(AttributeRow {
            id: row.get("id")?,
            symbol_id: row.get("symbol_id")?,
            key: row.get("key")?,
            value: row.get("value")?,
        })
    })
    .context("reading ir_attribute")
}

#[cfg(test)]
mod tests {
    use super::*;
    use sea_query::Alias;

    fn fresh() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        create(&conn).unwrap();
        conn
    }

    #[test]
    fn create_is_idempotent_and_makes_every_table() {
        let conn = fresh();
        create(&conn).unwrap();
        let mut q = Query::select();
        q.column(Alias::new("name"))
            .from(Alias::new("sqlite_master"))
            .and_where(Expr::col(Alias::new("type")).eq("table"));
        let names = db::fetch(&conn, &q, |row| row.get::<_, String>(0)).unwrap();
        for table in [
            "ir_snapshot",
            "ir_symbol",
            "ir_type",
            "ir_type_arg",
            "ir_signature",
            "ir_param",
            "ir_throws",
            "ir_type_param",
            "ir_type_param_bound",
            "ir_modifier",
            "ir_relation",
            "ir_attribute",
            "ir_unresolved",
        ] {
            assert!(names.iter().any(|n| n == table), "missing {table}");
        }
    }

    #[test]
    fn a_stored_kind_outside_the_vocabulary_is_an_error_on_read() {
        let conn = fresh();
        let mut insert = Query::insert();
        insert
            .into_table(IrSnapshot::Table)
            .columns([
                IrSnapshot::Language,
                IrSnapshot::Package,
                IrSnapshot::Tool,
                IrSnapshot::SchemaVersion,
            ])
            .values_panic(["go".into(), "p".into(), "t".into(), 1i64.into()]);
        db::exec(&conn, &insert).unwrap();

        let mut insert = Query::insert();
        insert
            .into_table(IrSymbol::Table)
            .columns([
                IrSymbol::SnapshotId,
                IrSymbol::Kind,
                IrSymbol::SourceKind,
                IrSymbol::SourceVisibility,
                IrSymbol::Name,
                IrSymbol::QualifiedName,
                IrSymbol::Internal,
                IrSymbol::Deprecated,
                IrSymbol::DeprecationForRemoval,
            ])
            .values_panic([
                1i64.into(),
                "Bogus".into(),
                "function".into(),
                "public".into(),
                "f".into(),
                "p.f".into(),
                0i64.into(),
                0i64.into(),
                0i64.into(),
            ]);
        db::exec(&conn, &insert).unwrap();
        assert!(symbols_of(&conn, 1).is_err());
    }

    #[test]
    fn a_flag_column_refuses_values_other_than_zero_and_one() {
        let conn = fresh();
        let mut insert = Query::insert();
        insert
            .into_table(IrSnapshot::Table)
            .columns([
                IrSnapshot::Language,
                IrSnapshot::Package,
                IrSnapshot::Tool,
                IrSnapshot::SchemaVersion,
            ])
            .values_panic(["go".into(), "p".into(), "t".into(), 1i64.into()]);
        db::exec(&conn, &insert).unwrap();
        let mut insert = Query::insert();
        insert
            .into_table(IrSymbol::Table)
            .columns([
                IrSymbol::SnapshotId,
                IrSymbol::SourceKind,
                IrSymbol::SourceVisibility,
                IrSymbol::Name,
                IrSymbol::QualifiedName,
                IrSymbol::Internal,
                IrSymbol::Deprecated,
                IrSymbol::DeprecationForRemoval,
            ])
            .values_panic([
                1i64.into(),
                "function".into(),
                "public".into(),
                "f".into(),
                "p.f".into(),
                2i64.into(),
                0i64.into(),
                0i64.into(),
            ]);
        assert!(db::exec(&conn, &insert).is_err());
    }
}
