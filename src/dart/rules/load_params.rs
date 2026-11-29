//! Loads the parameters of every callable of one snapshot, in position order.

use super::load::snapshot_symbol_ids;
use super::side::Side;
use super::sym::Param;
use crate::ir::schema::IrParam;
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Order, Query};
use std::collections::HashMap;

impl Side {
    /// Reads the parameters of the callables, with their written types and defaults.
    pub(super) fn add_params(
        &mut self,
        conn: &Connection,
        snapshot: i64,
        types: &HashMap<i64, String>,
        qname: &HashMap<i64, String>,
    ) -> Result<()> {
        let mut params = Query::select();
        params
            .columns([
                IrParam::SymbolId,
                IrParam::Position,
                IrParam::Name,
                IrParam::SourceKind,
                IrParam::TypeId,
                IrParam::Optional,
                IrParam::DefaultText,
            ])
            .from(IrParam::Table)
            .and_where(Expr::col(IrParam::SymbolId).in_subquery(snapshot_symbol_ids(snapshot)))
            .order_by(IrParam::SymbolId, Order::Asc)
            .order_by(IrParam::Position, Order::Asc);
        let param_rows = db::fetch(conn, &params, |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                Param {
                    pos: row.get("position")?,
                    name: row.get("name")?,
                    kind: row.get("source_kind")?,
                    ty: row
                        .get::<_, Option<i64>>("type_id")?
                        .and_then(|t| types.get(&t).cloned())
                        .unwrap_or_default(),
                    optional: row.get("optional")?,
                    default: row
                        .get::<_, Option<String>>("default_text")?
                        .unwrap_or_default(),
                },
            ))
        })?;
        for (id, p) in param_rows {
            if let Some(q) = qname.get(&id) {
                self.params.entry(q.clone()).or_default().push(p);
            }
        }
        Ok(())
    }
}
