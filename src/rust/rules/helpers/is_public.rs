//! Rust breakage rule helpers: is_public, group, modifier_rows, modifier_query.

use crate::ir::schema::{IrModifier, IrSymbol, SymbolRow};
use crate::ir::vocab::Visibility;
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};
use std::collections::HashMap;

/// Whether the symbol and every enclosing symbol is public, memoised in `memo`.
pub(crate) fn is_public(
    id: i64,
    by_id: &HashMap<i64, &SymbolRow>,
    memo: &mut HashMap<i64, bool>,
) -> bool {
    if let Some(&known) = memo.get(&id) {
        return known;
    }
    let Some(row) = by_id.get(&id) else {
        return false;
    };
    let own = row.visibility == Some(Visibility::Public);
    let enclosing = match (&row.parent_name, row.parent_id) {
        (None, _) => true,
        (Some(name), _) if name.is_empty() => true,
        (Some(_), Some(parent)) => is_public(parent, by_id, memo),
        (Some(_), None) => false,
    };
    let result = own && enclosing;
    memo.insert(id, result);
    result
}

/// Groups `(symbol id, value)` rows into a list of values per symbol.
pub(crate) fn group<V>(rows: Vec<(i64, V)>) -> HashMap<i64, Vec<V>> {
    let mut by_symbol: HashMap<i64, Vec<V>> = HashMap::new();
    for (symbol, value) in rows {
        by_symbol.entry(symbol).or_default().push(value);
    }
    by_symbol
}

/// Reads the modifier words of every symbol of one snapshot, keyed by symbol id.
pub(crate) fn modifier_rows(conn: &Connection, snapshot: i64) -> Result<Vec<(i64, String)>> {
    let rows = db::fetch(conn, &modifier_query(snapshot), |row| {
        Ok((
            row.get::<_, i64>("symbol_id")?,
            row.get::<_, Option<String>>("word")?,
        ))
    })?;
    Ok(rows
        .into_iter()
        .filter_map(|(id, word)| word.map(|w| (id, w)))
        .collect())
}

/// The raw modifier words of every symbol of the snapshot, in position order.
pub fn modifier_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrModifier::Table, IrModifier::SymbolId))
        .expr_as(
            Expr::col((IrModifier::Table, IrModifier::SourceKeyword)),
            Alias::new("word"),
        )
        .from(IrModifier::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id))
                .equals((IrModifier::Table, IrModifier::SymbolId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
        .order_by((IrModifier::Table, IrModifier::SymbolId), Order::Asc)
        .order_by((IrModifier::Table, IrModifier::Position), Order::Asc);
    q
}
