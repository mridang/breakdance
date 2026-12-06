//! The walk: seed rows unioned with the extension steps, as one recursive common table expression.

use super::seed::seed;
use super::step::extension;
use sea_query::{CommonTableExpression, Iden, UnionType};

/// The recursive reachability walk.
#[derive(Iden, Clone, Copy)]
pub(super) enum Walk {
    Table,
    Seed,
    Node,
    Depth,
    Path,
    Hidden,
}

/// The walk's CTE.
pub(super) fn walk(all_reaching: bool) -> CommonTableExpression {
    let mut anchor = seed(all_reaching);
    anchor.union(UnionType::All, extension(all_reaching));
    CommonTableExpression::new()
        .table_name(Walk::Table)
        .columns([
            Walk::Seed,
            Walk::Node,
            Walk::Depth,
            Walk::Path,
            Walk::Hidden,
        ])
        .query(anchor)
        .to_owned()
}
