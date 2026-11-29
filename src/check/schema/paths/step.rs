//! The walk's extension step: one more edge from a reached node, bounded in depth and free of
//! cycles.

use super::super::columns::{col, exists_in};
use super::super::names::{ApiSym, Edge, MAX_DEPTH};
use super::expr::{hidden, joined, joined_ends};
use super::walk::Walk;
use sea_query::{Expr, ExprTrait, Func, JoinType, Query, SelectStatement};

pub(super) fn extension(all_reaching: bool) -> SelectStatement {
    let mut step = Query::select()
        .column((Walk::Table, Walk::Seed))
        .column((Edge::Table, Edge::B))
        .expr(col(Walk::Table, Walk::Depth).add(1))
        .expr(joined(
            col(Walk::Table, Walk::Path),
            col(Edge::Table, Edge::B),
        ))
        .expr(col(Walk::Table, Walk::Hidden).add(hidden(col(Edge::Table, Edge::B))))
        .from(Walk::Table)
        .join(
            JoinType::InnerJoin,
            Edge::Table,
            col(Edge::Table, Edge::A).equals((Walk::Table, Walk::Node)),
        )
        .and_where(col(Walk::Table, Walk::Depth).lt(MAX_DEPTH))
        .and_where(
            Func::cust("instr")
                .args([
                    joined_ends(col(Walk::Table, Walk::Path)),
                    joined_ends(col(Edge::Table, Edge::B)),
                ])
                .eq(0),
        )
        .to_owned();
    if !all_reaching {
        step.and_where(
            Expr::exists(exists_in(
                ApiSym::Table,
                ApiSym::Id,
                col(Walk::Table, Walk::Node),
            ))
            .not(),
        );
    }
    step
}
