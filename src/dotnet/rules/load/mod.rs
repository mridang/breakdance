//! Reads one snapshot into the members the rules compare. Each table is read with one bulk query.

mod fields;
mod relations;
mod sql;
mod type_params;

use super::side::{Member, Side};
use crate::ir::schema::{SymbolRow, symbols_of};
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::{Connection, Row};
use sea_query::SelectStatement;
use std::collections::{BTreeSet, HashMap};
use std::hash::Hash;

/// Reads one snapshot into the members the rules compare, keyed by qualified name.
pub(crate) fn load(conn: &Connection, snapshot: i64) -> Result<Side> {
    let types: HashMap<i64, String> = rows(conn, &sql::types_table(), |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    })?
    .into_iter()
    .collect();

    let mut by_id: HashMap<i64, Member> = symbols_of(conn, snapshot)?
        .iter()
        .map(|row| (row.id, member(row, &types)))
        .collect();

    fields::load_modifiers(conn, snapshot, &mut by_id)?;
    fields::load_params(conn, snapshot, &types, &mut by_id)?;
    relations::load_signatures(conn, snapshot, &types, &mut by_id)?;
    relations::load_relations(conn, snapshot, &types, &mut by_id)?;
    type_params::load_type_params(conn, snapshot, &types, &mut by_id)?;
    relations::load_setters(conn, snapshot, &mut by_id)?;

    Ok(by_id
        .into_values()
        .map(|m| (m.qualified.clone(), m))
        .collect())
}

/// Runs one query and maps its rows, with a context that names the .NET rules.
pub(super) fn rows<T>(
    conn: &Connection,
    query: &SelectStatement,
    map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    db::fetch(conn, query, map).context("reading the IR for a .NET rule")
}

/// Groups `(owner, position, value)` rows by owner, each group in position order.
pub(super) fn ordered<K: Hash + Eq, V>(mut items: Vec<(K, i64, V)>) -> HashMap<K, Vec<V>> {
    items.sort_by_key(|(_, position, _)| *position);
    let mut out: HashMap<K, Vec<V>> = HashMap::new();
    for (owner, _, value) in items {
        out.entry(owner).or_default().push(value);
    }
    out
}

/// Builds the member of one symbol row, with its type text and no children yet.
fn member(row: &SymbolRow, types: &HashMap<i64, String>) -> Member {
    Member {
        qualified: row.qualified_name.clone(),
        kind: row.kind,
        kind_word: row
            .kind
            .map(|k| k.as_str().to_owned())
            .unwrap_or_else(|| row.source_kind.clone()),
        visibility: row.visibility,
        internal: row.internal,
        parent: row.parent_name.clone(),
        file: row.file.clone(),
        line: row.line,
        modifiers: BTreeSet::new(),
        ty: row.type_id.and_then(|t| types.get(&t).cloned()),
        signature: None,
        params: Vec::new(),
        supertypes: BTreeSet::new(),
        type_params: Vec::new(),
        setter: None,
        value: row.value.clone(),
    }
}
