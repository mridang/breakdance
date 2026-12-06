//! Leak targets: external types the policy does not allow, and hidden symbols that are not
//! package-level.

use super::super::names::{
    HiddenSym, LeakTarget, Node, RULE_DEPENDENCY_LEAK, RULE_INTERNAL_LEAK, Symbol,
};
use crate::store::db;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query};

/// Records a dependency leak for each disallowed external node and an internal leak for each
/// hidden symbol.
pub(super) fn leak_targets(conn: &Connection) -> rusqlite::Result<()> {
    db::exec(
        conn,
        Query::insert()
            .into_table(LeakTarget::Table)
            .columns([LeakTarget::NodeId, LeakTarget::Rule])
            .select_from(
                Query::select()
                    .column(Node::Id)
                    .expr(Expr::val(RULE_DEPENDENCY_LEAK))
                    .from(Node::Table)
                    .and_where(Expr::col(Node::Origin).eq("external"))
                    .and_where(Expr::col(Node::Allowed).eq(0))
                    .to_owned(),
            )
            .expect("columns match"),
    )?;

    db::exec(
        conn,
        Query::insert()
            .into_table(LeakTarget::Table)
            .columns([LeakTarget::NodeId, LeakTarget::Rule])
            .select_from(
                Query::select()
                    .column(HiddenSym::Id)
                    .expr(Expr::val(RULE_INTERNAL_LEAK))
                    .from(HiddenSym::Table)
                    .and_where(
                        Expr::col(HiddenSym::Id).in_subquery(
                            Query::select()
                                .column(Symbol::Id)
                                .from(Symbol::Table)
                                .and_where(Expr::col(Symbol::Kind).ne("package"))
                                .to_owned(),
                        ),
                    )
                    .to_owned(),
            )
            .expect("columns match"),
    )?;
    Ok(())
}
