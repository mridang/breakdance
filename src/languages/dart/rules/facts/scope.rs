//! The database scope of one snapshot and the shared written-type texts, as the Dart facts read
//! them.

use crate::ir::schema::{IrSymbol, IrType};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query, SelectStatement};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The `ir_type` texts keyed by their ids, shared by both snapshots.
pub struct TypeTexts(HashMap<i64, String>);

impl TypeTexts {
    /// Reads every written type text of the database.
    pub fn load(conn: &Connection) -> Result<Self> {
        let q = Query::select()
            .columns([IrType::Id, IrType::Text])
            .from(IrType::Table)
            .to_owned();
        let rows = db::fetch(conn, &q, |row| {
            Ok((row.get::<_, i64>("id")?, row.get::<_, String>("text")?))
        })?;
        Ok(TypeTexts(rows.into_iter().collect()))
    }

    /// The written text of a type id, when the database has it.
    pub fn text(&self, id: i64) -> Option<&String> {
        self.0.get(&id)
    }
}

/// One snapshot, as the `ir_symbol` rows it owns.
pub struct SnapshotScope(pub i64);

impl SnapshotScope {
    /// The `ir_symbol` ids of this snapshot, as a subquery.
    pub fn symbol_ids(&self) -> SelectStatement {
        Query::select()
            .column(IrSymbol::Id)
            .from(IrSymbol::Table)
            .and_where(Expr::col(IrSymbol::SnapshotId).eq(self.0))
            .to_owned()
    }
}

/// Pairs grouped under their key: each key maps to the set of its values, in order.
pub struct Grouped;

impl Grouped {
    /// Groups the pairs by their key. The sorted set makes each group contiguous.
    pub fn by_key<K: Ord + Clone, V: Ord + Clone>(
        pairs: BTreeSet<(K, V)>,
    ) -> BTreeMap<K, BTreeSet<V>> {
        let sorted: Vec<(K, V)> = pairs.into_iter().collect();
        sorted
            .chunk_by(|a, b| a.0 == b.0)
            .map(|group| {
                (
                    group[0].0.clone(),
                    group.iter().map(|(_, v)| v.clone()).collect(),
                )
            })
            .collect()
    }
}
