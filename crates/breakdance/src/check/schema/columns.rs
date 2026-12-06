//! Column definitions and expression helpers shared by the schema statements.

use sea_query::{ColumnDef, Expr, ExprTrait, Iden, Query, SelectStatement, Table};

pub(super) fn flag<C: Iden + Copy + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col)
        .integer()
        .not_null()
        .check(Expr::col(col).is_in([0, 1]))
        .to_owned()
}

pub(super) fn text<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).text().not_null().to_owned()
}

pub(super) fn id_table<T: Iden + 'static, C: Iden + 'static>(
    table: T,
    col: C,
) -> sea_query::TableCreateStatement {
    Table::create()
        .table(table)
        .col(ColumnDef::new(col).text().not_null().primary_key())
        .to_owned()
}

pub(super) fn col<T: Iden + 'static, C: Iden + 'static>(table: T, column: C) -> Expr {
    Expr::col((table, column))
}

pub(super) fn exists_in<T: Iden + Copy + 'static, C: Iden + Copy + 'static>(
    table: T,
    column: C,
    equals: Expr,
) -> SelectStatement {
    Query::select()
        .expr(Expr::val(1))
        .from(table)
        .and_where(col(table, column).eq(equals))
        .to_owned()
}
