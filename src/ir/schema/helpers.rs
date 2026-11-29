use super::idents::Idx;
use sea_query::{
    ColumnDef, Expr, ExprTrait, ForeignKey, ForeignKeyCreateStatement, Iden, Index,
    IndexCreateStatement,
};

pub(super) fn fk<T: Iden + 'static, C: Iden + 'static>(
    table: T,
    col: C,
    to_table: impl Iden + 'static,
    to_col: impl Iden + 'static,
) -> ForeignKeyCreateStatement {
    ForeignKey::create()
        .from(table, col)
        .to(to_table, to_col)
        .to_owned()
}

pub(super) fn flag<C: Iden + Copy + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col)
        .boolean()
        .not_null()
        .check(Expr::col(col).is_in([0, 1]))
        .to_owned()
}

pub(super) fn opt_flag<C: Iden + Copy + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col)
        .boolean()
        .check(Expr::col(col).is_in([0, 1]))
        .to_owned()
}

pub(super) fn int<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).integer().not_null().to_owned()
}

pub(super) fn opt_int<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).integer().to_owned()
}

pub(super) fn text<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).text().not_null().to_owned()
}

pub(super) fn opt_text<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).text().to_owned()
}

/// An `INTEGER PRIMARY KEY AUTOINCREMENT` column.
pub(super) fn serial<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col)
        .integer()
        .not_null()
        .auto_increment()
        .primary_key()
        .to_owned()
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
