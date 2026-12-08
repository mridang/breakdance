use super::helpers::*;
use super::idents::*;
use rusqlite::Connection;
use sea_query::{
    ColumnDef, Expr, ExprTrait, ForeignKey, Index, SqliteQueryBuilder, Table, TableCreateStatement,
};

pub(super) fn revision_table() -> TableCreateStatement {
    Table::create()
        .table(Revision::Table)
        .if_not_exists()
        .col(
            ColumnDef::new(Revision::Id)
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(text(Revision::Language))
        .col(
            ColumnDef::new(Revision::SourceFormat)
                .text()
                .not_null()
                .check(Expr::col(Revision::SourceFormat).is_in(["html", "json", "xml"])),
        )
        .col(text(Revision::Tool))
        .col(text(Revision::CreatedAt))
        .col(text(Revision::Sha256))
        .col(ColumnDef::new(Revision::RawBlob).blob().not_null())
        .col(text(Revision::InputNames))
        .col(text(Revision::InputLengths))
        .col(text(Revision::Package))
        .col(int(Revision::SchemaVersion))
        .col(opt_text(Revision::ToolVersion))
        .col(opt_text(Revision::FormatVersion))
        .to_owned()
}

pub(super) fn symbol_table() -> TableCreateStatement {
    Table::create()
        .table(Symbol::Table)
        .if_not_exists()
        .col(int(Symbol::RevisionId))
        .col(int(Symbol::Position))
        .col(text(Symbol::Id))
        .col(text(Symbol::Kind))
        .col(text(Symbol::Visibility))
        .col(text(Symbol::Name))
        .col(opt_text(Symbol::Parent))
        .col(flag(Symbol::Internal))
        .col(opt_text(Symbol::Docs))
        .col(opt_text(Symbol::Value))
        .col(flag(Symbol::HasSignature))
        .col(flag(Symbol::Deprecated))
        .col(opt_text(Symbol::DeprecatedMessage))
        .col(opt_text(Symbol::DeprecatedSince))
        .col(flag(Symbol::DeprecatedForRemoval))
        .col(opt_text(Symbol::ExtraJson))
        .col(ColumnDef::new(Symbol::FilePos).integer())
        .col(Locations::line_column())
        .primary_key(
            Index::create()
                .col(Symbol::RevisionId)
                .col(Symbol::Position),
        )
        .foreign_key(&mut revision_fk(Symbol::Table, Symbol::RevisionId))
        .foreign_key(
            ForeignKey::create()
                .from(Symbol::Table, (Symbol::RevisionId, Symbol::FilePos))
                .to(
                    SourceFile::Table,
                    (SourceFile::RevisionId, SourceFile::Position),
                ),
        )
        .to_owned()
}

/// The schema of symbol locations: the `source_file` table, the location columns of `symbol`
/// and the migration that adds them to an older store.
pub(super) struct Locations;

impl Locations {
    /// The nullable line of a symbol, which needs a file: a line alone is refused.
    fn line_column() -> ColumnDef {
        ColumnDef::new(Symbol::Line)
            .integer()
            .check(
                Expr::col(Symbol::Line)
                    .is_null()
                    .or(Expr::col(Symbol::FilePos).is_not_null()),
            )
            .to_owned()
    }

    /// The files of each revision. A path is stored once per revision and symbols name it by its
    /// position, so a file that declares many symbols is not repeated on every symbol row. The
    /// primary key serves the symbol read's lookup by position; the unique key serves the write's
    /// lookup by path.
    pub(super) fn table() -> TableCreateStatement {
        Table::create()
            .table(SourceFile::Table)
            .if_not_exists()
            .col(int(SourceFile::RevisionId))
            .col(int(SourceFile::Position))
            .col(text(SourceFile::Path))
            .primary_key(
                Index::create()
                    .col(SourceFile::RevisionId)
                    .col(SourceFile::Position),
            )
            .index(
                Index::create()
                    .unique()
                    .col(SourceFile::RevisionId)
                    .col(SourceFile::Path),
            )
            .foreign_key(&mut revision_fk(SourceFile::Table, SourceFile::RevisionId))
            .to_owned()
    }

    /// Adds the location columns to a `symbol` table that a store written before they existed
    /// created without them. The migration is additive: old rows read back with no location.
    pub(super) fn add_columns(conn: &Connection) -> rusqlite::Result<()> {
        let present: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM pragma_table_info('symbol') WHERE name = 'file_pos')",
            [],
            |row| row.get(0),
        )?;
        if present {
            return Ok(());
        }
        [
            Table::alter()
                .table(Symbol::Table)
                .add_column(ColumnDef::new(Symbol::FilePos).integer())
                .to_owned(),
            Table::alter()
                .table(Symbol::Table)
                .add_column(ColumnDef::new(Symbol::Line).integer())
                .to_owned(),
        ]
        .iter()
        .try_for_each(|stmt| {
            conn.execute(&stmt.to_string(SqliteQueryBuilder), [])
                .map(|_| ())
        })
    }
}

#[cfg(test)]
#[path = "revision.test.rs"]
mod tests;
