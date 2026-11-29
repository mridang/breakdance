use crate::ir::schema;
use rusqlite::Connection;
use sea_query::Iden;

#[derive(Iden, Clone, Copy)]
pub(super) enum SchemaVersion {
    Table,
    Version,
    Name,
}

/// One schema step. `version` numbers are consecutive from 1 and never reused.
pub(super) struct Migration {
    pub(super) version: i64,
    pub(super) name: &'static str,
    pub(super) up: fn(&Connection) -> rusqlite::Result<()>,
}

pub(super) const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    name: "create_ir_tables",
    up: schema::create,
}];

/// The newest schema version this binary knows.
pub fn latest() -> i64 {
    MIGRATIONS.last().map_or(0, |m| m.version)
}
