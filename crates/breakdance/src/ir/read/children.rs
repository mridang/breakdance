//! The rows a snapshot's symbols hold, read once per table for the whole snapshot and grouped by
//! the symbol that owns them. Reading a snapshot then costs a fixed number of queries, not several
//! for every symbol and every type reference.

use crate::ir::schema::{
    self, AttributeRow, ModifierRow, ParamRow, RelationRow, Scope, SignatureRow, TypeParamRow,
    TypeRow,
};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::HashMap;
use std::hash::Hash;

/// One snapshot's child rows, grouped by owner. Each group is in the order the model gives it:
/// attributes by insertion, the rest by position.
#[derive(Default)]
pub(super) struct Children {
    /// Attributes by symbol id.
    pub(super) attributes: HashMap<i64, Vec<AttributeRow>>,
    /// Modifiers by symbol id.
    pub(super) modifiers: HashMap<i64, Vec<ModifierRow>>,
    /// Relations (supertypes) by symbol id.
    pub(super) relations: HashMap<i64, Vec<RelationRow>>,
    /// Type parameters by symbol id.
    pub(super) type_params: HashMap<i64, Vec<TypeParamRow>>,
    /// Bound type ids by type parameter id.
    pub(super) bounds: HashMap<i64, Vec<i64>>,
    /// Signature rows by symbol id.
    pub(super) signatures: HashMap<i64, SignatureRow>,
    /// Parameters by symbol id.
    pub(super) params: HashMap<i64, Vec<ParamRow>>,
    /// Thrown type ids by symbol id.
    pub(super) throws: HashMap<i64, Vec<i64>>,
    /// Every type reference in the database by id.
    pub(super) types: HashMap<i64, TypeRow>,
    /// Argument type ids by type id.
    pub(super) type_args: HashMap<i64, Vec<i64>>,
}

impl Children {
    /// Reads every child table once for the snapshot, and the type tables once for the database.
    pub(super) fn load(conn: &Connection, snapshot_id: i64) -> Result<Self> {
        let scope = Scope::Snapshot(snapshot_id);
        Ok(Self {
            attributes: group(
                schema::attributes_in(conn, scope)?,
                |r| r.symbol_id,
                |r| r.id,
            ),
            modifiers: group(
                schema::modifiers_in(conn, scope)?,
                |r| r.symbol_id,
                |r| r.position,
            ),
            relations: group(
                schema::relations_in(conn, scope)?,
                |r| r.symbol_id,
                |r| r.position,
            ),
            type_params: group(
                schema::type_params_in(conn, scope)?,
                |r| r.symbol_id,
                |r| r.position,
            ),
            bounds: ordered(schema::bounds_in(conn, scope)?),
            signatures: schema::signatures_in(conn, scope)?.into_iter().collect(),
            params: group(
                schema::params_in(conn, scope)?,
                |r| r.symbol_id,
                |r| r.position,
            ),
            throws: ordered(schema::throws_in(conn, scope)?),
            types: schema::types_all(conn)?
                .into_iter()
                .map(|row| (row.id, row))
                .collect(),
            type_args: ordered(schema::type_args_all(conn)?),
        })
    }
}

/// Groups rows by the key they name and sorts each group by its order key.
fn group<T, K: Hash + Eq>(
    rows: Vec<T>,
    key: impl Fn(&T) -> K,
    order: impl Fn(&T) -> i64,
) -> HashMap<K, Vec<T>> {
    let mut groups: HashMap<K, Vec<T>> = HashMap::new();
    for row in rows {
        groups.entry(key(&row)).or_default().push(row);
    }
    for members in groups.values_mut() {
        members.sort_by_key(&order);
    }
    groups
}

/// Groups `(owner, position, value)` triples by owner, each owner's values in position order.
fn ordered<K: Hash + Eq>(rows: Vec<(K, i64, i64)>) -> HashMap<K, Vec<i64>> {
    let mut groups: HashMap<K, Vec<(i64, i64)>> = HashMap::new();
    for (owner, position, value) in rows {
        groups.entry(owner).or_default().push((position, value));
    }
    groups
        .into_iter()
        .map(|(owner, mut members)| {
            members.sort_by_key(|(position, _)| *position);
            (owner, members.into_iter().map(|(_, value)| value).collect())
        })
        .collect()
}

/// The rows an owner holds in a grouped table, or none.
pub(super) fn of<T>(groups: &HashMap<i64, Vec<T>>, owner: i64) -> &[T] {
    groups.get(&owner).map_or(&[], Vec::as_slice)
}

#[cfg(test)]
#[path = "children.test.rs"]
mod tests;
