use super::extras::*;
use super::helpers::*;
use sea_query::{ColumnDef, Expr, ExprTrait, Index, Table, TableCreateStatement};

pub(super) fn symbol_word_table() -> TableCreateStatement {
    Table::create()
        .table(SymbolWord::Table)
        .if_not_exists()
        .col(int(SymbolWord::RevisionId))
        .col(int(SymbolWord::SymbolPos))
        .col(text(SymbolWord::Owner))
        .col(
            ColumnDef::new(SymbolWord::Kind)
                .text()
                .not_null()
                .check(Expr::col(SymbolWord::Kind).is_in(["modifier", "annotation"])),
        )
        .col(int(SymbolWord::Position))
        .col(text(SymbolWord::Text))
        .primary_key(
            Index::create()
                .col(SymbolWord::RevisionId)
                .col(SymbolWord::SymbolPos)
                .col(SymbolWord::Kind)
                .col(SymbolWord::Position),
        )
        .foreign_key(&mut revision_fk(SymbolWord::Table, SymbolWord::RevisionId))
        .to_owned()
}

pub(super) fn unresolved_table() -> TableCreateStatement {
    Table::create()
        .table(Unresolved::Table)
        .if_not_exists()
        .col(int(Unresolved::RevisionId))
        .col(int(Unresolved::Position))
        .col(opt_text(Unresolved::Symbol))
        .col(text(Unresolved::Reason))
        .primary_key(
            Index::create()
                .col(Unresolved::RevisionId)
                .col(Unresolved::Position),
        )
        .foreign_key(&mut revision_fk(Unresolved::Table, Unresolved::RevisionId))
        .to_owned()
}

pub(super) fn snapshot_extra_table() -> TableCreateStatement {
    Table::create()
        .table(SnapshotExtra::Table)
        .if_not_exists()
        .col(int(SnapshotExtra::RevisionId))
        .col(text(SnapshotExtra::Key))
        .col(text(SnapshotExtra::Value))
        .primary_key(
            Index::create()
                .col(SnapshotExtra::RevisionId)
                .col(SnapshotExtra::Key),
        )
        .foreign_key(&mut revision_fk(
            SnapshotExtra::Table,
            SnapshotExtra::RevisionId,
        ))
        .to_owned()
}
