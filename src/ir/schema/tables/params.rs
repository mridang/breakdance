use crate::ir::schema::helpers::*;
use crate::ir::schema::idents::*;
use sea_query::{Index, Table, TableCreateStatement};

pub(super) fn param_table() -> TableCreateStatement {
    Table::create()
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
        .to_owned()
}

pub(super) fn throws_table() -> TableCreateStatement {
    Table::create()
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
        .to_owned()
}

pub(super) fn type_param_table() -> TableCreateStatement {
    Table::create()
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
        .to_owned()
}
