//! The public symbols of one snapshot, read from the IR tables into facts keyed by name.

use super::public::{Public, PublicParam};
use super::public_set::PublicIds;
use crate::ir::schema::{self, SymbolRow};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet};

/// The public symbols of one snapshot, keyed by qualified name.
pub struct Side {
    symbols: BTreeMap<String, Public>,
}

impl Side {
    /// Reads the public symbols of a snapshot.
    pub fn load(conn: &Connection, snapshot_id: i64) -> Result<Side> {
        let rows = db::fetch(
            conn,
            &PublicIds::for_snapshot(snapshot_id),
            SymbolRow::from_row,
        )?;
        let symbols = rows
            .into_iter()
            .map(|row| Self::read(conn, row))
            .collect::<Result<Vec<Public>>>()?;
        Ok(Side {
            symbols: symbols
                .into_iter()
                .map(|p| (p.qualified_name.clone(), p))
                .collect(),
        })
    }

    /// The symbol with this qualified name, when the side has it.
    pub fn get(&self, name: &str) -> Option<&Public> {
        self.symbols.get(name)
    }

    /// Whether the side has a symbol with this qualified name.
    pub fn contains(&self, name: &str) -> bool {
        self.symbols.contains_key(name)
    }

    /// Every public symbol of the side, in qualified name order.
    pub fn symbols(&self) -> impl Iterator<Item = &Public> {
        self.symbols.values()
    }

    /// Reads one symbol row and the signature, types, supertypes, modifiers and type parameters
    /// that belong to it.
    fn read(conn: &Connection, row: SymbolRow) -> Result<Public> {
        let signature = schema::signature_of(conn, row.id)?;
        let attr = match (&signature, row.type_id, &row.value) {
            (None, None, None) => None,
            (None, Some(ty), _) => Some(Self::type_text(conn, ty)?),
            (None, None, Some(_)) => Some(String::new()),
            (Some(_), _, _) => None,
        };
        let returns = signature
            .as_ref()
            .and_then(|s| s.returns_type_id)
            .map(|ty| Self::type_text(conn, ty))
            .transpose()?;
        let params = if signature.is_some() {
            schema::params_of(conn, row.id)?
                .into_iter()
                .map(|p| -> Result<PublicParam> {
                    let ty = match p.type_id {
                        Some(ty) => Self::type_text(conn, ty)?,
                        None => String::new(),
                    };
                    Ok(PublicParam {
                        position: p.position,
                        name: p.name,
                        ty,
                        optional: p.optional,
                        source_kind: p.source_kind,
                        default: p.default_text,
                    })
                })
                .collect::<Result<Vec<PublicParam>>>()?
        } else {
            Vec::new()
        };
        let supertypes = schema::relations_of(conn, row.id)?
            .into_iter()
            .map(|relation| Self::type_text(conn, relation.type_id))
            .collect::<Result<Vec<String>>>()?;
        let modifiers: BTreeSet<String> = schema::modifiers_of(conn, row.id)?
            .into_iter()
            .map(|m| m.source_keyword)
            .collect();
        let type_params = schema::type_params_of(conn, row.id)?
            .into_iter()
            .map(|param| -> Result<(String, BTreeSet<String>)> {
                let bounds = schema::bounds_of(conn, param.id)?
                    .into_iter()
                    .map(|bound| Self::type_text(conn, bound))
                    .collect::<Result<BTreeSet<String>>>()?;
                Ok((param.name, bounds))
            })
            .collect::<Result<BTreeMap<String, BTreeSet<String>>>>()?;
        let kind = row
            .kind
            .map(|k| k.as_str().to_string())
            .unwrap_or_else(|| row.source_kind.clone());
        Ok(Public {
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
            value: row.value,
            type_params,
        })
    }

    /// The written text of a stored type.
    fn type_text(conn: &Connection, type_id: i64) -> Result<String> {
        Ok(schema::type_row(conn, type_id)?.text)
    }
}
