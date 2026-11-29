use super::helpers::*;
use super::idents::*;
use sea_query::{ColumnDef, Expr, ExprTrait, Index, Table, TableCreateStatement};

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
                .check(Expr::col(Revision::SourceFormat).is_in(["json", "html"])),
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
        .primary_key(
            Index::create()
                .col(Symbol::RevisionId)
                .col(Symbol::Position),
        )
        .foreign_key(&mut revision_fk(Symbol::Table, Symbol::RevisionId))
        .to_owned()
}
