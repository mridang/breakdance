use super::idents::Revision;
use sea_query::{
    ColumnDef, Expr, ExprTrait, ForeignKey, ForeignKeyCreateStatement, Iden, Index,
    IndexCreateStatement,
};

/// Index names.
#[derive(Iden, Clone, Copy)]
pub(super) enum Idx {
    RevisionSha,
    SymbolId,
    SymbolParent,
    TypeRefOwner,
    TypeRefParent,
    TypeRefTarget,
    TypeRefSymbol,
    ParamOwner,
    TypeParamOwner,
    SymbolWordOwner,
    UnresolvedSymbol,
}

pub(super) fn revision_fk<T: Iden + 'static, C: Iden + 'static>(
    table: T,
    col: C,
) -> ForeignKeyCreateStatement {
    ForeignKey::create()
        .from(table, col)
        .to(Revision::Table, Revision::Id)
        .to_owned()
}

pub(super) fn flag<C: Iden + Copy + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col)
        .integer()
        .not_null()
        .check(Expr::col(col).is_in([0, 1]))
        .to_owned()
}

pub(super) fn int<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).integer().not_null().to_owned()
}

pub(super) fn text<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).text().not_null().to_owned()
}

pub(super) fn opt_text<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).text().to_owned()
}

pub(super) fn index(
    name: Idx,
    table: impl Iden + 'static,
    cols: &[&dyn Fn(&mut IndexCreateStatement)],
) -> IndexCreateStatement {
    let mut stmt = Index::create()
        .if_not_exists()
        .name(name.to_string())
        .table(table)
        .to_owned();
    for col in cols {
        col(&mut stmt);
    }
    stmt
}
