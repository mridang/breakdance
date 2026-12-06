use super::insert;
use crate::ir::schema::IrSnapshot;
use crate::model::Snapshot;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::Query;

pub(super) fn insert_snapshot(conn: &Connection, snapshot: &Snapshot) -> Result<i64> {
    let mut stmt = Query::insert();
    stmt.into_table(IrSnapshot::Table)
        .columns([
            IrSnapshot::Language,
            IrSnapshot::Package,
            IrSnapshot::Tool,
            IrSnapshot::ToolVersion,
            IrSnapshot::FormatVersion,
            IrSnapshot::SchemaVersion,
        ])
        .values_panic([
            snapshot.language.clone().into(),
            snapshot.package.clone().into(),
            snapshot.source.tool.clone().into(),
            snapshot.source.tool_version.clone().into(),
            snapshot.source.format_version.clone().into(),
            i64::from(snapshot.schema_version).into(),
        ]);
    insert(conn, &stmt)?;
    Ok(conn.last_insert_rowid())
}
