//! Rust breakage rule helpers: relation_query.

use crate::ir::schema::{IrRelation, IrSymbol, IrType};
use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};

/// Selects the relation rows of one snapshot: the supertypes and trait impls the rules compare.
pub fn relation_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrRelation::Table, IrRelation::SymbolId))
        .expr_as(
            Expr::col((IrRelation::Table, IrRelation::SourceRelation)),
            Alias::new("relation"),
        )
        .expr_as(
            Expr::col((IrType::Table, IrType::Text)),
            Alias::new("type_text"),
        )
        .from(IrRelation::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id))
                .equals((IrRelation::Table, IrRelation::SymbolId)),
        )
        .left_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id)).equals((IrRelation::Table, IrRelation::TypeId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
        .order_by((IrRelation::Table, IrRelation::SymbolId), Order::Asc)
        .order_by((IrRelation::Table, IrRelation::Position), Order::Asc);
    q
}
