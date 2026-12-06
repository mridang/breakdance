//! The ranked rows: the first (shortest) path per seed, node and leak rule.

use super::super::columns::col;
use super::super::names::{LeakTarget, RULE_DEPENDENCY_LEAK};
use super::walk::Walk;
use sea_query::{
    CommonTableExpression, Expr, ExprTrait, Func, Iden, JoinType, Order, OverStatement, Query,
    WindowStatement,
};

#[derive(Iden, Clone, Copy)]
pub(super) enum Ranked {
    Table,
    Seed,
    Node,
    Rule,
    Path,
    Rn,
}

/// Ranks each walk row within its seed, node and rule.
pub(super) fn ranked() -> CommonTableExpression {
    let mut window = WindowStatement::partition_by((Walk::Table, Walk::Seed));
    window.add_partition_by(col(Walk::Table, Walk::Node));
    window.add_partition_by(col(LeakTarget::Table, LeakTarget::Rule));
    window.order_by((Walk::Table, Walk::Depth), Order::Asc);
    window.order_by((Walk::Table, Walk::Path), Order::Asc);
    let ranked_select = Query::select()
        .column((Walk::Table, Walk::Seed))
        .column((Walk::Table, Walk::Node))
        .column((LeakTarget::Table, LeakTarget::Rule))
        .column((Walk::Table, Walk::Path))
        .expr_window_as(Func::cust("ROW_NUMBER"), window, Ranked::Rn)
        .from(Walk::Table)
        .join(
            JoinType::InnerJoin,
            LeakTarget::Table,
            col(LeakTarget::Table, LeakTarget::NodeId).equals((Walk::Table, Walk::Node)),
        )
        .cond_where(
            Expr::col((LeakTarget::Table, LeakTarget::Rule))
                .eq(RULE_DEPENDENCY_LEAK)
                .or(col(Walk::Table, Walk::Hidden).eq(1)),
        )
        .to_owned();
    CommonTableExpression::new()
        .table_name(Ranked::Table)
        .columns([
            Ranked::Seed,
            Ranked::Node,
            Ranked::Rule,
            Ranked::Path,
            Ranked::Rn,
        ])
        .query(ranked_select)
        .to_owned()
}
