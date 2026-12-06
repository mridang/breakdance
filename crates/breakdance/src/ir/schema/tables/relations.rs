use crate::ir::schema::helpers::*;
use crate::ir::schema::idents::*;
use sea_query::{Index, Table, TableCreateStatement};

pub(super) fn relation_table() -> TableCreateStatement {
    Table::create()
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
        .to_owned()
}

pub(super) fn attribute_table() -> TableCreateStatement {
    Table::create()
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
        .to_owned()
}

pub(super) fn unresolved_table() -> TableCreateStatement {
    Table::create()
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
        .to_owned()
}
