//! Decides which symbols are public API by checking each one and its enclosing scopes.

use super::query::symbol_row::SymbolRow;
use std::collections::{HashMap, HashSet};

pub(crate) fn public_ids(rows: &[SymbolRow]) -> HashSet<i64> {
    let by_id: HashMap<i64, &SymbolRow> = rows.iter().map(|r| (r.id, r)).collect();
    let mut memo = HashMap::new();
    rows.iter()
        .filter(|r| is_public(r.id, &by_id, &mut memo))
        .map(|r| r.id)
        .collect()
}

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
    let own = row.visibility.as_deref() == Some("public");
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
