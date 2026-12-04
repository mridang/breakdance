//! The SQL that selects the public API of a snapshot: public symbols whose every ancestor is
//! public.

use crate::ir::schema::{IrSymbol, SYMBOL_COLUMNS};
use crate::ir::vocab::Visibility;
use sea_query::{
    CommonTableExpression, Expr, ExprTrait, Iden, JoinType, Order, Query, UnionType, WithClause,
    WithQuery,
};

/// The recursive set of public symbols: public, with every ancestor public.
#[derive(Iden, Clone, Copy)]
pub(super) enum PublicSet {
    #[iden = "public_symbol"]
    Table,
    Id,
}

/// The ids of the symbols of one snapshot that are public API. The anchor is a root (no parent);
/// each step adds a public symbol whose parent is already in the set.
pub(super) fn public_ids(snapshot_id: i64) -> WithQuery {
    let mut anchor = Query::select();
    anchor
        .column(IrSymbol::Id)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot_id))
        .and_where(Expr::col(IrSymbol::Visibility).eq(Visibility::Public.as_str()))
        .and_where(Expr::col(IrSymbol::ParentName).is_null());
    let mut step = Query::select();
    step.column((IrSymbol::Table, IrSymbol::Id))
        .from(IrSymbol::Table)
        .join(
            JoinType::InnerJoin,
            PublicSet::Table,
            Expr::col((IrSymbol::Table, IrSymbol::ParentId))
                .equals((PublicSet::Table, PublicSet::Id)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot_id))
        .and_where(
            Expr::col((IrSymbol::Table, IrSymbol::Visibility)).eq(Visibility::Public.as_str()),
        );
    anchor.union(UnionType::Distinct, step);
    let cte = CommonTableExpression::new()
        .table_name(PublicSet::Table)
        .columns([PublicSet::Id])
        .query(anchor)
        .to_owned();

    let members = Query::select()
        .column(PublicSet::Id)
        .from(PublicSet::Table)
        .to_owned();
    Query::select()
        .columns(SYMBOL_COLUMNS)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot_id))
        .and_where(Expr::col(IrSymbol::Id).in_subquery(members))
        .order_by(IrSymbol::QualifiedName, Order::Asc)
        .to_owned()
        .with(WithClause::new().recursive(true).cte(cte).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use sea_query::SqliteQueryBuilder;
    use sea_query_rusqlite::RusqliteBinder;

    #[test]
    fn the_public_set_reads_through_the_snapshot_index() {
        let conn = Connection::open_in_memory().unwrap();
        crate::ir::schema::create(&conn).unwrap();
        let (sql, values) = public_ids(1).build_rusqlite(SqliteQueryBuilder);
        let mut stmt = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
        let details: Vec<String> = stmt
            .query_map(&*values.as_params(), |row| row.get::<_, String>(3))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        let joined = details.join(" | ");
        assert!(!joined.contains("SCAN ir_symbol"), "full scan: {joined}");
        assert!(
            joined.contains("ir_symbol_snapshot_visibility"),
            "plan: {joined}"
        );
    }
}
