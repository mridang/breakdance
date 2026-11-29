//! The shortest-path walk from public-API symbols to leaked types: one ranked row per seed, node
//! and rule.

mod expr;
mod ranked;
mod seed;
mod step;
mod walk;

use super::columns::col;
use super::names::Node;
use ranked::Ranked;
use sea_query::{ExprTrait, JoinType, Order, Query, WithClause, WithQuery};

/// Shortest path from each public-API seed to each leaked type.
///
/// With `all_reaching` off the walk stops at public-API symbols (each reports its own signature)
/// and a seed does not step into its own members; on, it is the raw closure and every enclosing
/// symbol reports too. Depth is bounded at [`MAX_DEPTH`]; paths never revisit a node. `hidden`
/// counts non-public-API symbols on the path: an internal leak is reported only for the first
/// one (hidden = 1), a dependency leak at any hidden count.
pub fn paths(all_reaching: bool) -> WithQuery {
    let walk = walk::walk(all_reaching);
    let ranked = ranked::ranked();
    Query::select()
        .column((Ranked::Table, Ranked::Seed))
        .column((Ranked::Table, Ranked::Node))
        .column((Ranked::Table, Ranked::Rule))
        .column((Ranked::Table, Ranked::Path))
        .column((Node::Table, Node::Text))
        .column((Node::Table, Node::Origin))
        .from(Ranked::Table)
        .join(
            JoinType::LeftJoin,
            Node::Table,
            col(Node::Table, Node::Id).equals((Ranked::Table, Ranked::Node)),
        )
        .and_where(col(Ranked::Table, Ranked::Rn).eq(1))
        .order_by((Ranked::Table, Ranked::Rule), Order::Asc)
        .order_by((Ranked::Table, Ranked::Seed), Order::Asc)
        .order_by((Ranked::Table, Ranked::Node), Order::Asc)
        .to_owned()
        .with(
            WithClause::new()
                .recursive(true)
                .cte(walk)
                .cte(ranked)
                .to_owned(),
        )
}
