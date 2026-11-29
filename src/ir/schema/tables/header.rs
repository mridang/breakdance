use crate::ir::schema::helpers::*;
use crate::ir::schema::idents::*;
use sea_query::{Index, Table, TableCreateStatement};

pub(super) fn snapshot_table() -> TableCreateStatement {
    Table::create()
        .table(IrSnapshot::Table)
        .if_not_exists()
        .col(serial(IrSnapshot::Id))
        .col(text(IrSnapshot::Language))
        .col(text(IrSnapshot::Package))
        .col(text(IrSnapshot::Tool))
        .col(opt_text(IrSnapshot::ToolVersion))
        .col(opt_text(IrSnapshot::FormatVersion))
        .col(int(IrSnapshot::SchemaVersion))
        .to_owned()
}

pub(super) fn ty_table() -> TableCreateStatement {
    Table::create()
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
        .to_owned()
}

pub(super) fn type_arg_table() -> TableCreateStatement {
    Table::create()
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
        .to_owned()
}
