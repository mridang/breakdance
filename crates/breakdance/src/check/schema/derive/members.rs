//! Member edges: each symbol points at its visible members.

use super::super::columns::col;
use super::super::names::{BasePublic, Edge, KIND_MEMBER, Symbol};
use crate::store::db;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, JoinType, OnConflict, Query};

/// Adds a `member` edge from each symbol to each of its visible members.
pub(super) fn members(conn: &Connection) -> rusqlite::Result<()> {
    db::exec(
        conn,
        Query::insert()
            .into_table(Edge::Table)
            .columns([Edge::A, Edge::B, Edge::Kind])
            .select_from(
                Query::select()
                    .column((Symbol::Table, Symbol::ParentId))
                    .column((Symbol::Table, Symbol::Id))
                    .expr(Expr::val(KIND_MEMBER))
                    .from(Symbol::Table)
                    .join(
                        JoinType::InnerJoin,
                        BasePublic::Table,
                        col(BasePublic::Table, BasePublic::Id).equals((Symbol::Table, Symbol::Id)),
                    )
                    .and_where(col(Symbol::Table, Symbol::ParentId).is_not_null())
                    .to_owned(),
            )
            .expect("columns match")
            .on_conflict(OnConflict::new().do_nothing().to_owned()),
    )?;
    Ok(())
}
