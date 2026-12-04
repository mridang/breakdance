//! Rows of one snapshot grouped by the symbol they belong to.

use std::collections::BTreeMap;

/// Rows keyed by their symbol id and their place in the query. The rows of one symbol form one
/// ordered range of the map, so grouping needs no mutable map while the query order is kept.
pub struct RowsBySymbol<V> {
    rows: BTreeMap<(i64, usize), V>,
}

impl<V: Clone> RowsBySymbol<V> {
    /// Keeps the query order of the rows, so each symbol's rows come back in that order.
    pub fn new(rows: Vec<(i64, V)>) -> Self {
        let rows = rows
            .into_iter()
            .enumerate()
            .map(|(place, (symbol, value))| ((symbol, place), value))
            .collect();
        Self { rows }
    }

    /// The rows of one symbol, in query order.
    pub fn of(&self, symbol: i64) -> Vec<V> {
        self.rows
            .range((symbol, 0)..=(symbol, usize::MAX))
            .map(|(_, value)| value.clone())
            .collect()
    }
}
