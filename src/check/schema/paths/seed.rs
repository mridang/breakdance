//! The walk's seed rows: one per edge out of a public-API symbol.

use super::super::columns::col;
use super::super::names::{ApiSym, Edge, KIND_MEMBER};
use super::expr::{hidden, joined};
use sea_query::{Expr, ExprTrait, JoinType, Query, SelectStatement};

pub(super) fn seed(all_reaching: bool) -> SelectStatement {
    let mut anchor = Query::select()
        .column((ApiSym::Table, ApiSym::Id))
        .column((Edge::Table, Edge::B))
        .expr(Expr::val(1))
        .expr(joined(
            col(ApiSym::Table, ApiSym::Id),
            col(Edge::Table, Edge::B),
        ))
        .expr(hidden(col(Edge::Table, Edge::B)))
        .from(ApiSym::Table)
        .join(
            JoinType::InnerJoin,
            Edge::Table,
            col(Edge::Table, Edge::A).equals((ApiSym::Table, ApiSym::Id)),
        )
        .to_owned();
    if !all_reaching {
        anchor.and_where(col(Edge::Table, Edge::Kind).ne(KIND_MEMBER));
    }
    anchor
}
