//! Reads the public symbols of one snapshot into the facts the Swift rules compare.

use super::public::{Public, PublicParam};
use super::public_set::public_ids;
use crate::ir::schema::{self, SymbolRow};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet};

/// The written text of a stored type.
fn text_of(conn: &Connection, type_id: i64) -> Result<String> {
    Ok(schema::type_row(conn, type_id)?.text)
}

/// The public symbols of a snapshot, keyed by qualified name.
pub(super) fn load(conn: &Connection, snapshot_id: i64) -> Result<BTreeMap<String, Public>> {
    let rows = db::fetch(conn, &public_ids(snapshot_id), SymbolRow::from_row)?;
    let mut out = BTreeMap::new();
    for row in rows {
        let signature = schema::signature_of(conn, row.id)?;
        let attr = match (&signature, row.type_id, &row.value) {
            (None, None, None) => None,
            (None, Some(ty), _) => Some(text_of(conn, ty)?),
            (None, None, Some(_)) => Some(String::new()),
            (Some(_), _, _) => None,
        };
        let returns = match signature.as_ref().and_then(|s| s.returns_type_id) {
            Some(ty) => Some(text_of(conn, ty)?),
            None => None,
        };
        let mut params = Vec::new();
        if signature.is_some() {
            for p in schema::params_of(conn, row.id)? {
                let ty = match p.type_id {
                    Some(ty) => text_of(conn, ty)?,
                    None => String::new(),
                };
                params.push(PublicParam {
                    position: p.position,
                    name: p.name,
                    ty,
                    optional: p.optional,
                    source_kind: p.source_kind,
                    default: p.default_text,
                });
            }
        }
        let mut supertypes = Vec::new();
        for relation in schema::relations_of(conn, row.id)? {
            supertypes.push(text_of(conn, relation.type_id)?);
        }
        let modifiers: BTreeSet<String> = schema::modifiers_of(conn, row.id)?
            .into_iter()
            .map(|m| m.source_keyword)
            .collect();
        let mut type_params = BTreeMap::new();
        for param in schema::type_params_of(conn, row.id)? {
            let mut bounds = BTreeSet::new();
            for bound in schema::bounds_of(conn, param.id)? {
                bounds.insert(text_of(conn, bound)?);
            }
            type_params.insert(param.name, bounds);
        }
        let value = row.value.clone();
        let kind = row
            .kind
            .map(|k| k.as_str().to_string())
            .unwrap_or_else(|| row.source_kind.clone());
        out.insert(
            row.qualified_name.clone(),
            Public {
                qualified_name: row.qualified_name,
                kind,
                parent: row.parent_name,
                file: row.file,
                line: row.line,
                attr,
                returns,
                params,
                supertypes,
                modifiers,
                value,
                type_params,
            },
        );
    }
    Ok(out)
}
