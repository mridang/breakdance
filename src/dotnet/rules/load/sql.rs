//! The select statements of the .NET rule loader: rows of one table under one snapshot.

use crate::ir::schema::{IrSymbol, IrType, IrTypeParam, IrTypeParamBound};
use sea_query::{Expr, ExprTrait, Iden, Query, SelectStatement};

/// Rows of `table` for one snapshot, each joined to its symbol. `cols` are columns of `table`.
pub(super) fn under_symbol<T: Iden + Copy + 'static>(
    table: T,
    symbol_col: T,
    cols: &[T],
    snapshot: i64,
) -> SelectStatement {
    let mut query = Query::select();
    query
        .columns(cols.iter().map(|col| (table, *col)))
        .from(table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((table, symbol_col)).equals((IrSymbol::Table, IrSymbol::Id)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot));
    query
}

/// Bounds of the type parameters of one snapshot: type parameter id, position, bound type id.
pub(super) fn bounds_under(snapshot: i64) -> SelectStatement {
    let mut query = Query::select();
    query
        .columns([
            (IrTypeParamBound::Table, IrTypeParamBound::TypeParamId),
            (IrTypeParamBound::Table, IrTypeParamBound::Position),
            (IrTypeParamBound::Table, IrTypeParamBound::TypeId),
        ])
        .from(IrTypeParamBound::Table)
        .inner_join(
            IrTypeParam::Table,
            Expr::col((IrTypeParamBound::Table, IrTypeParamBound::TypeParamId))
                .equals((IrTypeParam::Table, IrTypeParam::Id)),
        )
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrTypeParam::Table, IrTypeParam::SymbolId))
                .equals((IrSymbol::Table, IrSymbol::Id)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot));
    query
}

/// Every type id and its written text.
pub(super) fn types_table() -> SelectStatement {
    let mut query = Query::select();
    query
        .columns([IrType::Id, IrType::Text])
        .from(IrType::Table);
    query
}
