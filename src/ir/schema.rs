//! Tables of the normalised IR (`ir_` prefix), kept in the same SQLite file as the store but
//! separate from it. Every normalised column sits next to the raw word it was derived from
//! (`kind` / `source_kind`, `visibility` / `source_visibility`, `modifier` / `source_keyword`,
//! `param_kind` is derived from the snapshot's own word and recorded in `ir_attribute` when it
//! has no clean mapping, and so on). Typed row structs read the rows back.

use super::vocab::{Modifier, ParamKind, RelationKind, SymbolKind, Visibility, VisibilityBasis};
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::{Connection, Row};
use sea_query::{
    ColumnDef, Expr, ExprTrait, ForeignKey, ForeignKeyCreateStatement, Iden, Index,
    IndexCreateStatement, Order, Query, SelectStatement, SqliteQueryBuilder, Table,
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
    Name,
    QualifiedName,
    File,
    Line,
}

#[derive(Iden, Clone, Copy)]
pub enum IrParam {
    Table,
    SymbolId,
    Position,
    Name,
    TypeText,
    ParamKind,
    HasDefault,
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
    ToName,
    ToId,
}

#[derive(Iden, Clone, Copy)]
pub enum IrAttribute {
    Table,
    Id,
    SymbolId,
    Key,
    Value,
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
    #[iden = "ir_relation_to"]
    RelationTarget,
    #[iden = "ir_attribute_symbol"]
    AttributeSymbol,
}

/// Every column of `ir_symbol`, in the order `SymbolRow::from_row` reads them by name.
pub const SYMBOL_COLUMNS: [IrSymbol; 12] = [
    IrSymbol::Id,
    IrSymbol::SnapshotId,
    IrSymbol::Kind,
    IrSymbol::SourceKind,
    IrSymbol::Visibility,
    IrSymbol::SourceVisibility,
    IrSymbol::VisibilityBasis,
    IrSymbol::ParentId,
    IrSymbol::Name,
    IrSymbol::QualifiedName,
    IrSymbol::File,
    IrSymbol::Line,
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

/// Creates every `ir_` table and index (idempotent).
pub fn create(conn: &Connection) -> rusqlite::Result<()> {
    let snapshot = Table::create()
        .table(IrSnapshot::Table)
        .if_not_exists()
        .col(
            ColumnDef::new(IrSnapshot::Id)
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(text(IrSnapshot::Language))
        .col(text(IrSnapshot::Package))
        .col(text(IrSnapshot::Tool))
        .col(opt_text(IrSnapshot::ToolVersion))
        .col(opt_text(IrSnapshot::FormatVersion))
        .col(int(IrSnapshot::SchemaVersion))
        .to_owned();

    let symbol = Table::create()
        .table(IrSymbol::Table)
        .if_not_exists()
        .col(
            ColumnDef::new(IrSymbol::Id)
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(int(IrSymbol::SnapshotId))
        .col(opt_text(IrSymbol::Kind))
        .col(text(IrSymbol::SourceKind))
        .col(opt_text(IrSymbol::Visibility))
        .col(text(IrSymbol::SourceVisibility))
        .col(opt_text(IrSymbol::VisibilityBasis))
        .col(opt_int(IrSymbol::ParentId))
        .col(text(IrSymbol::Name))
        .col(text(IrSymbol::QualifiedName))
        .col(opt_text(IrSymbol::File))
        .col(opt_int(IrSymbol::Line))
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
        .to_owned();

    let param = Table::create()
        .table(IrParam::Table)
        .if_not_exists()
        .col(int(IrParam::SymbolId))
        .col(int(IrParam::Position))
        .col(text(IrParam::Name))
        .col(opt_text(IrParam::TypeText))
        .col(opt_text(IrParam::ParamKind))
        .col(flag(IrParam::HasDefault))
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
        .to_owned();

    let modifier = Table::create()
        .table(IrModifier::Table)
        .if_not_exists()
        .col(int(IrModifier::SymbolId))
        .col(int(IrModifier::Position))
        .col(text(IrModifier::Modifier))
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
        .col(text(IrRelation::ToName))
        .col(opt_int(IrRelation::ToId))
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
            IrRelation::ToId,
            IrSymbol::Table,
            IrSymbol::Id,
        ))
        .to_owned();

    let attribute = Table::create()
        .table(IrAttribute::Table)
        .if_not_exists()
        .col(
            ColumnDef::new(IrAttribute::Id)
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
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

    // The breakage rules look symbols up by (snapshot, qualified name) and by (snapshot,
    // visibility); the parent and relation indexes serve the tree and type walks.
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
            Idx::RelationTarget,
            IrRelation::Table,
            &[&|i| {
                i.col(IrRelation::ToId);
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

    db::create(conn, &snapshot)?;
    db::create(conn, &symbol)?;
    db::create(conn, &param)?;
    db::create(conn, &modifier)?;
    db::create(conn, &relation)?;
    db::create(conn, &attribute)?;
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
    pub name: String,
    pub qualified_name: String,
    pub file: Option<String>,
    pub line: Option<i64>,
}

/// A row of `ir_param`.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamRow {
    pub symbol_id: i64,
    pub position: i64,
    pub name: String,
    pub type_text: Option<String>,
    pub param_kind: Option<ParamKind>,
    pub has_default: bool,
}

/// A row of `ir_modifier`.
#[derive(Debug, Clone, PartialEq)]
pub struct ModifierRow {
    pub symbol_id: i64,
    pub position: i64,
    pub modifier: Modifier,
    pub source_keyword: String,
}

/// A row of `ir_relation`.
#[derive(Debug, Clone, PartialEq)]
pub struct RelationRow {
    pub symbol_id: i64,
    pub position: i64,
    pub kind: Option<RelationKind>,
    pub source_relation: String,
    pub to_name: String,
    pub to_id: Option<i64>,
}

/// A row of `ir_attribute`.
#[derive(Debug, Clone, PartialEq)]
pub struct AttributeRow {
    pub id: i64,
    pub symbol_id: i64,
    pub key: String,
    pub value: String,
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
            name: row.get("name")?,
            qualified_name: row.get("qualified_name")?,
            file: row.get("file")?,
            line: row.get("line")?,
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

/// Parameters of one symbol, in position order.
pub fn params_of(conn: &Connection, symbol_id: i64) -> Result<Vec<ParamRow>> {
    let mut q = Query::select();
    q.columns([
        IrParam::SymbolId,
        IrParam::Position,
        IrParam::Name,
        IrParam::TypeText,
        IrParam::ParamKind,
        IrParam::HasDefault,
    ])
    .from(IrParam::Table)
    .and_where(Expr::col(IrParam::SymbolId).eq(symbol_id))
    .order_by(IrParam::Position, Order::Asc);
    db::fetch(conn, &q, |row| {
        Ok(ParamRow {
            symbol_id: row.get("symbol_id")?,
            position: row.get("position")?,
            name: row.get("name")?,
            type_text: row.get("type_text")?,
            param_kind: word_opt(row, "param_kind")?,
            has_default: row.get("has_default")?,
        })
    })
    .context("reading ir_param")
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
            modifier: word_opt(row, "modifier")?.ok_or(rusqlite::Error::InvalidQuery)?,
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
        IrRelation::ToName,
        IrRelation::ToId,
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
            to_name: row.get("to_name")?,
            to_id: row.get("to_id")?,
        })
    })
    .context("reading ir_relation")
}

/// Attributes of one symbol (language-specific extras with no normalised column).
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

/// Builds the `EXPLAIN`-able query of a statement, for plan checks in tests.
pub fn select_sql(select: &SelectStatement) -> String {
    select.to_string(SqliteQueryBuilder)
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
            "ir_param",
            "ir_modifier",
            "ir_relation",
            "ir_attribute",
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
            ])
            .values_panic([
                1i64.into(),
                "Bogus".into(),
                "function".into(),
                "public".into(),
                "f".into(),
                "p.f".into(),
            ]);
        db::exec(&conn, &insert).unwrap();
        assert!(symbols_of(&conn, 1).is_err());
    }
}
