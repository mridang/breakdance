use crate::ir::schema::helpers::*;
use crate::ir::schema::idents::*;
use sea_query::{Table, TableCreateStatement};

pub(super) fn symbol_table() -> TableCreateStatement {
    Table::create()
        .table(IrSymbol::Table)
        .if_not_exists()
        .col(serial(IrSymbol::Id))
        .col(int(IrSymbol::SnapshotId))
        .col(opt_text(IrSymbol::Kind))
        .col(text(IrSymbol::SourceKind))
        .col(opt_text(IrSymbol::Visibility))
        .col(text(IrSymbol::SourceVisibility))
        .col(opt_text(IrSymbol::VisibilityBasis))
        .col(opt_int(IrSymbol::ParentId))
        .col(opt_text(IrSymbol::ParentName))
        .col(text(IrSymbol::Name))
        .col(text(IrSymbol::QualifiedName))
        .col(opt_text(IrSymbol::File))
        .col(opt_int(IrSymbol::Line))
        .col(opt_int(IrSymbol::TypeId))
        .col(opt_text(IrSymbol::Value))
        .col(opt_text(IrSymbol::Docs))
        .col(flag(IrSymbol::Internal))
        .col(flag(IrSymbol::Deprecated))
        .col(opt_text(IrSymbol::DeprecationMessage))
        .col(opt_text(IrSymbol::DeprecationSince))
        .col(flag(IrSymbol::DeprecationForRemoval))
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
        .foreign_key(&mut fk(
            IrSymbol::Table,
            IrSymbol::TypeId,
            IrType::Table,
            IrType::Id,
        ))
        .to_owned()
}

pub(super) fn signature_table() -> TableCreateStatement {
    Table::create()
        .table(IrSignature::Table)
        .if_not_exists()
        .col(int(IrSignature::SymbolId).primary_key())
        .col(opt_int(IrSignature::ReturnsTypeId))
        .foreign_key(&mut fk(
            IrSignature::Table,
            IrSignature::SymbolId,
            IrSymbol::Table,
            IrSymbol::Id,
        ))
        .foreign_key(&mut fk(
            IrSignature::Table,
            IrSignature::ReturnsTypeId,
            IrType::Table,
            IrType::Id,
        ))
        .to_owned()
}
