//! Loads one snapshot from the store into the facts that the rules compare.

use crate::ir::schema::{
    attributes_of, modifiers_of, params_of, relations_of, signature_of, symbols_of, type_row,
};
use crate::languages::php::rules::side::*;
use crate::languages::php::rules::sym::*;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::BTreeMap;

impl Side {
    /// Reads one snapshot from the store into the facts the rules compare, keyed by qualified name.
    pub(crate) fn load(conn: &Connection, snapshot: i64) -> Result<Self> {
        let mut symbols = BTreeMap::new();
        for row in symbols_of(conn, snapshot)? {
            let ty = match row.type_id {
                Some(id) => Some(type_row(conn, id)?.text),
                None => None,
            };
            let modifiers = modifiers_of(conn, row.id)?
                .into_iter()
                .filter_map(|m| m.modifier)
                .collect();
            let mut supertypes = Vec::new();
            for relation in relations_of(conn, row.id)? {
                let target = type_row(conn, relation.type_id)?;
                supertypes.push(target.target_name.unwrap_or(target.text));
            }
            let signature = match signature_of(conn, row.id)? {
                None => None,
                Some(sig) => {
                    let returns = match sig.returns_type_id {
                        Some(id) => Some(type_row(conn, id)?.text),
                        None => None,
                    };
                    let returns_by_ref = attributes_of(conn, row.id)?
                        .iter()
                        .any(|a| a.key == "ext.returns_by_ref" && a.value == "true");
                    let mut params = Vec::new();
                    for p in params_of(conn, row.id)? {
                        let ty = match p.type_id {
                            Some(id) => Some(type_row(conn, id)?.text),
                            None => None,
                        };
                        params.push(Param {
                            name: p.name,
                            by_ref: p.source_kind == "by_ref",
                            optional: p.optional,
                            variadic: p.source_kind == "variadic",
                            ty,
                        });
                    }
                    Some(Signature {
                        returns,
                        returns_by_ref,
                        params,
                    })
                }
            };
            symbols.insert(
                row.qualified_name.clone(),
                Sym {
                    kind: row.kind,
                    visibility: row.visibility,
                    parent: row.parent_name,
                    internal: row.internal,
                    modifiers,
                    ty,
                    value: row.value,
                    supertypes,
                    signature,
                    file: row.file,
                    line: row.line,
                },
            );
        }
        Ok(Side { symbols })
    }
}
