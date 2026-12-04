use super::types::{from_word, optional_type, signature, type_ref};
use crate::ir::schema::{self, SymbolRow};
use crate::model::{Deprecation, Location, Supertype, Symbol, TypeParam};
use anyhow::{Context, Result, bail};
use rusqlite::Connection;

fn type_params(conn: &Connection, symbol_id: i64) -> Result<Vec<TypeParam>> {
    schema::type_params_of(conn, symbol_id)?
        .into_iter()
        .map(|tp| {
            let bounds = schema::bounds_of(conn, tp.id)?
                .into_iter()
                .map(|b| type_ref(conn, b))
                .collect::<Result<Vec<_>>>()?;
            Ok(TypeParam {
                name: tp.name,
                bounds,
                variance: tp.variance,
                default: optional_type(conn, tp.default_type_id)?,
            })
        })
        .collect()
}

fn supertypes(conn: &Connection, symbol_id: i64) -> Result<Vec<Supertype>> {
    schema::relations_of(conn, symbol_id)?
        .into_iter()
        .map(|r| {
            Ok(Supertype {
                relation: r.source_relation,
                ty: type_ref(conn, r.type_id)?,
            })
        })
        .collect()
}

fn deprecation(row: &SymbolRow) -> Option<Deprecation> {
    row.deprecated.then(|| Deprecation {
        message: row.deprecation_message.clone(),
        since: row.deprecation_since.clone(),
        for_removal: row.deprecation_for_removal,
    })
}

pub(super) fn symbol(conn: &Connection, row: &SymbolRow) -> Result<Symbol> {
    let attributes = schema::attributes_of(conn, row.id)?;
    let annotations = attributes
        .iter()
        .filter(|a| a.key == "annotation")
        .map(|a| a.value.clone())
        .collect();
    let mut ext = std::collections::BTreeMap::new();
    for attr in attributes.iter().filter(|a| a.key.starts_with("ext.")) {
        let value = serde_json::from_str(&attr.value)
            .with_context(|| format!("ext value of {} is not JSON", attr.key))?;
        ext.insert(attr.key["ext.".len()..].to_string(), value);
    }
    let location = match (&row.file, row.line) {
        (Some(file), line) => Some(Location {
            file: file.clone(),
            line: line
                .map(u32::try_from)
                .transpose()
                .context("line out of range")?,
        }),
        (None, None) => None,
        (None, Some(_)) => bail!("symbol {} has a line without a file", row.qualified_name),
    };
    let modifiers = schema::modifiers_of(conn, row.id)?
        .into_iter()
        .map(|m| m.source_keyword)
        .collect();
    Ok(Symbol {
        id: row.qualified_name.clone(),
        kind: from_word(&row.source_kind)?,
        name: row.name.clone(),
        parent: row.parent_name.clone(),
        visibility: from_word(&row.source_visibility)?,
        modifiers,
        type_params: type_params(conn, row.id)?,
        supertypes: supertypes(conn, row.id)?,
        signature: signature(conn, row.id)?,
        ty: optional_type(conn, row.type_id)?,
        value: row.value.clone(),
        deprecated: deprecation(row),
        internal: row.internal,
        docs: row.docs.clone(),
        annotations,
        location,
        ext,
    })
}
