//! Rust breakage rule helpers: load.

use crate::ir::schema;
use crate::ir::schema::symbols_of;
use crate::ir::vocab::Visibility;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};

use super::*;

/// Loads one snapshot from the database into the facts the rules compare.
impl Side {
    pub(crate) fn load(conn: &Connection, snapshot: i64) -> Result<Side> {
        let rows = symbols_of(conn, snapshot)?;
        let public = public_ids(&rows);
        let mut modifiers = group(modifier_rows(conn, snapshot)?);
        let mut attrs = attribute_rows(conn, snapshot)?;
        let mut relations = relation_rows(conn, snapshot)?;

        let mut side = Side {
            symbols: Vec::with_capacity(rows.len()),
            index: HashMap::with_capacity(rows.len()),
            public: HashSet::new(),
            names: HashSet::new(),
            internal: HashSet::new(),
            types: HashMap::new(),
            params: HashMap::new(),
            returns: HashMap::new(),
        };
        for row in rows {
            if public.contains(&row.id) {
                side.public.insert(row.qualified_name.clone());
            }
            if row.visibility == Some(Visibility::Internal) {
                side.internal.insert(row.qualified_name.clone());
            }
            if let Some(ty) = row.type_id {
                let text = schema::type_row(conn, ty)?.text;
                side.types.insert(row.qualified_name.clone(), text);
            }
            if matches!(row.source_kind.as_str(), "function" | "method") {
                let mut params = Vec::new();
                for p in schema::params_of(conn, row.id)? {
                    let ty = match p.type_id {
                        Some(ty) => Some(schema::type_row(conn, ty)?.text),
                        None => None,
                    };
                    params.push((p.name, ty));
                }
                side.params.insert(row.qualified_name.clone(), params);
                let returns = schema::signature_of(conn, row.id)?.and_then(|s| s.returns_type_id);
                if let Some(ty) = returns {
                    let text = schema::type_row(conn, ty)?.text;
                    side.returns.insert(row.qualified_name.clone(), text);
                }
            }
            side.names.insert(row.name.clone());
            let attrs = attrs.remove(&row.id).unwrap_or_default();
            side.index
                .insert(row.qualified_name.clone(), side.symbols.len());
            side.symbols.push(Symbol {
                relations: relations.remove(&row.id).unwrap_or_default(),
                modifiers: modifiers
                    .remove(&row.id)
                    .unwrap_or_default()
                    .into_iter()
                    .collect(),
                attrs,
                qualified: row.qualified_name,
                name: row.name,
                source_kind: row.source_kind,
                parent: row.parent_name.filter(|p| !p.is_empty()),
                value: row.value.filter(|v| !v.is_empty()),
                deprecated: row.deprecated,
                file: row.file,
                line: row.line,
            });
        }
        Ok(side)
    }
}
