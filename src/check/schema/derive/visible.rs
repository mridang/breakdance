//! The visible-symbol walk: a symbol is visible when it and every ancestor is public or protected
//! and not internal.

use super::super::columns::col;
use super::super::names::{BasePublic, Symbol};
use crate::store::db;
use rusqlite::Connection;
use sea_query::{
    CommonTableExpression, ExprTrait, Iden, JoinType, Query, SelectStatement, UnionType, WithClause,
};

/// The recursive visibility walk.
#[derive(Iden, Clone, Copy)]
enum P {
    Table,
    Id,
}

pub(super) fn base_public(conn: &Connection) -> rusqlite::Result<()> {
    let visible = |s: &mut SelectStatement| {
        s.and_where(col(Symbol::Table, Symbol::Visibility).is_in(["public", "protected"]))
            .and_where(col(Symbol::Table, Symbol::Internal).eq(0));
    };

    let mut anchor = Query::select()
        .column((Symbol::Table, Symbol::Id))
        .from(Symbol::Table)
        .and_where(col(Symbol::Table, Symbol::ParentId).is_null())
        .to_owned();
    visible(&mut anchor);
    let mut step = Query::select()
        .column((Symbol::Table, Symbol::Id))
        .from(Symbol::Table)
        .join(
            JoinType::InnerJoin,
            P::Table,
            col(Symbol::Table, Symbol::ParentId).equals((P::Table, P::Id)),
        )
        .to_owned();
    visible(&mut step);
    anchor.union(UnionType::Distinct, step);
    let walk = CommonTableExpression::new()
        .table_name(P::Table)
        .columns([P::Id])
        .query(anchor)
        .to_owned();
    let base = Query::insert()
        .into_table(BasePublic::Table)
        .columns([BasePublic::Id])
        .select_from(Query::select().column(P::Id).from(P::Table).to_owned())
        .expect("columns match")
        .to_owned();
    let base = base.with(WithClause::new().recursive(true).cte(walk).to_owned());
    db::exec(conn, &base)?;
    Ok(())
}
