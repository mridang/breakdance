use crate::ir::schema::helpers::*;
use crate::ir::schema::idents::*;
use sea_query::{Index, Table, TableCreateStatement};

pub(super) fn bound_table() -> TableCreateStatement {
    Table::create()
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
        .to_owned()
}

pub(super) fn modifier_table() -> TableCreateStatement {
    Table::create()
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
        .to_owned()
}
