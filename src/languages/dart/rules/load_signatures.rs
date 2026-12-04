//! Loads the return type of each callable of one snapshot, and the written type or value of each
//! non-callable attribute.

use super::load::snapshot_symbol_ids;
use super::side::Side;
use crate::ir::schema::{IrSignature, SymbolRow};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query};
use std::collections::{HashMap, HashSet};

impl Side {
    /// Reads the written return type of every callable and returns the ids of the callables.
    pub(super) fn add_signatures(
        &mut self,
        conn: &Connection,
        snapshot: i64,
        types: &HashMap<i64, String>,
        qname: &HashMap<i64, String>,
    ) -> Result<HashSet<i64>> {
        let mut sigs = Query::select();
        sigs.columns([IrSignature::SymbolId, IrSignature::ReturnsTypeId])
            .from(IrSignature::Table)
            .and_where(Expr::col(IrSignature::SymbolId).in_subquery(snapshot_symbol_ids(snapshot)));
        let sig_rows = db::fetch(conn, &sigs, |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                row.get::<_, Option<i64>>("returns_type_id")?,
            ))
        })?;
        let callables: HashSet<i64> = sig_rows.iter().map(|(id, _)| *id).collect();
        for (id, returns) in &sig_rows {
            if let (Some(q), Some(t)) = (qname.get(id), returns.and_then(|t| types.get(&t))) {
                self.returns.insert(q.clone(), t.clone());
            }
        }
        Ok(callables)
    }

    /// Adds the written type or value of every non-callable symbol that carries one.
    pub(super) fn add_attributes(
        &mut self,
        rows: &[SymbolRow],
        callables: &HashSet<i64>,
        types: &HashMap<i64, String>,
    ) {
        for r in rows {
            if callables.contains(&r.id) || (r.type_id.is_none() && r.value.is_none()) {
                continue;
            }
            let ty = r
                .type_id
                .and_then(|t| types.get(&t).cloned())
                .unwrap_or_default();
            self.attrs.insert(r.qualified_name.clone(), ty);
        }
    }
}
