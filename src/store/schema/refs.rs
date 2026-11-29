use super::helpers::*;
use super::idents::*;
use sea_query::{ColumnDef, Expr, ExprTrait, Index, Table, TableCreateStatement};

pub(super) fn type_ref_table() -> TableCreateStatement {
    Table::create()
        .table(TypeRef::Table)
        .if_not_exists()
        .col(int(TypeRef::RevisionId))
        .col(int(TypeRef::RefId))
        .col(int(TypeRef::SymbolPos))
        .col(text(TypeRef::Owner))
        .col(text(TypeRef::Role))
        .col(int(TypeRef::Slot))
        .col(int(TypeRef::Position))
        .col(ColumnDef::new(TypeRef::ParentRef).integer())
        .col(opt_text(TypeRef::Label))
        .col(text(TypeRef::Text))
        .col(text(TypeRef::Origin))
        .col(opt_text(TypeRef::Target))
        .col(
            ColumnDef::new(TypeRef::Nullable)
                .integer()
                .check(Expr::col(TypeRef::Nullable).is_in([0, 1])),
        )
        .col(opt_text(TypeRef::ExtraJson))
        .primary_key(Index::create().col(TypeRef::RevisionId).col(TypeRef::RefId))
        .foreign_key(&mut revision_fk(TypeRef::Table, TypeRef::RevisionId))
        .to_owned()
}

pub(super) fn param_table() -> TableCreateStatement {
    Table::create()
        .table(Param::Table)
        .if_not_exists()
        .col(int(Param::RevisionId))
        .col(int(Param::SymbolPos))
        .col(text(Param::Owner))
        .col(int(Param::Position))
        .col(text(Param::Name))
        .col(text(Param::Kind))
        .col(flag(Param::Optional))
        .col(opt_text(Param::DefaultValue))
        .primary_key(
            Index::create()
                .col(Param::RevisionId)
                .col(Param::SymbolPos)
                .col(Param::Position),
        )
        .foreign_key(&mut revision_fk(Param::Table, Param::RevisionId))
        .to_owned()
}

pub(super) fn type_param_table() -> TableCreateStatement {
    Table::create()
        .table(TypeParam::Table)
        .if_not_exists()
        .col(int(TypeParam::RevisionId))
        .col(int(TypeParam::SymbolPos))
        .col(text(TypeParam::Owner))
        .col(int(TypeParam::Position))
        .col(text(TypeParam::Name))
        .col(opt_text(TypeParam::Variance))
        .primary_key(
            Index::create()
                .col(TypeParam::RevisionId)
                .col(TypeParam::SymbolPos)
                .col(TypeParam::Position),
        )
        .foreign_key(&mut revision_fk(TypeParam::Table, TypeParam::RevisionId))
        .to_owned()
}
