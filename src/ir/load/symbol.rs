use super::{insert, map_kind, map_visibility, model_word, visibility_basis};
use crate::ir::schema::IrSymbol;
use crate::model::{self, Snapshot};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query};

pub(super) fn set_symbol_column(
    conn: &Connection,
    id: i64,
    col: IrSymbol,
    value: i64,
) -> Result<()> {
    let mut update = Query::update();
    update
        .table(IrSymbol::Table)
        .value(col, value)
        .and_where(Expr::col(IrSymbol::Id).eq(id));
    db::exec(conn, &update)?;
    Ok(())
}

pub(super) fn insert_symbol(
    conn: &Connection,
    snapshot: &Snapshot,
    snapshot_id: i64,
    symbol: &model::Symbol,
) -> Result<i64> {
    let kind = map_kind(symbol.kind).map(|k| k.as_str().to_string());
    let visibility = map_visibility(symbol.visibility);
    let basis = visibility.map(|_| visibility_basis(&snapshot.language));
    let (file, line) = match &symbol.location {
        Some(location) => (Some(location.file.clone()), Some(i64::from(location.line))),
        None => (None, None),
    };
    let deprecation = symbol.deprecated.as_ref();
    let mut stmt = Query::insert();
    stmt.into_table(IrSymbol::Table)
        .columns([
            IrSymbol::SnapshotId,
            IrSymbol::Kind,
            IrSymbol::SourceKind,
            IrSymbol::Visibility,
            IrSymbol::SourceVisibility,
            IrSymbol::VisibilityBasis,
            IrSymbol::ParentName,
            IrSymbol::Name,
            IrSymbol::QualifiedName,
            IrSymbol::File,
            IrSymbol::Line,
            IrSymbol::Value,
            IrSymbol::Docs,
            IrSymbol::Internal,
            IrSymbol::Deprecated,
            IrSymbol::DeprecationMessage,
            IrSymbol::DeprecationSince,
            IrSymbol::DeprecationForRemoval,
        ])
        .values_panic([
            snapshot_id.into(),
            kind.into(),
            model_word(&symbol.kind).into(),
            visibility.map(|v| v.as_str().to_string()).into(),
            model_word(&symbol.visibility).into(),
            basis.map(|b| b.as_str().to_string()).into(),
            symbol.parent.clone().into(),
            symbol.name.clone().into(),
            symbol.id.clone().into(),
            file.into(),
            line.into(),
            symbol.value.clone().into(),
            symbol.docs.clone().into(),
            i64::from(symbol.internal).into(),
            i64::from(deprecation.is_some()).into(),
            deprecation.and_then(|d| d.message.clone()).into(),
            deprecation.and_then(|d| d.since.clone()).into(),
            i64::from(deprecation.is_some_and(|d| d.for_removal)).into(),
        ]);
    insert(conn, &stmt)?;
    Ok(conn.last_insert_rowid())
}
