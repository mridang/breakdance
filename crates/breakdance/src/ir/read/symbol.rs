use super::children::{Children, of};
use super::types::from_word;
use crate::ir::LINKED_ATTRIBUTE;
use crate::ir::schema::SymbolRow;
use crate::model::{Deprecation, Location, Supertype, Symbol, TypeParam};
use anyhow::{Context, Result, bail};

fn type_params(children: &Children, symbol_id: i64) -> Result<Vec<TypeParam>> {
    of(&children.type_params, symbol_id)
        .iter()
        .map(|tp| {
            let bounds = of(&children.bounds, tp.id)
                .iter()
                .map(|&b| children.type_ref(b))
                .collect::<Result<Vec<_>>>()?;
            Ok(TypeParam {
                name: tp.name.clone(),
                bounds,
                variance: tp.variance.clone(),
                default: children.optional_type(tp.default_type_id)?,
            })
        })
        .collect()
}

fn supertypes(children: &Children, symbol_id: i64) -> Result<Vec<Supertype>> {
    of(&children.relations, symbol_id)
        .iter()
        .map(|r| {
            Ok(Supertype {
                relation: r.source_relation.clone(),
                ty: children.type_ref(r.type_id)?,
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

pub(super) fn symbol(children: &Children, row: &SymbolRow) -> Result<Symbol> {
    let attributes = of(&children.attributes, row.id);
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
    let linked = attributes.iter().any(|a| a.key == LINKED_ATTRIBUTE);
    let location = match (&row.file, row.line) {
        (Some(file), line) => Some(Location {
            linked,
            file: file.clone(),
            line: line
                .map(u32::try_from)
                .transpose()
                .context("line out of range")?,
        }),
        (None, None) => None,
        (None, Some(_)) => bail!("symbol {} has a line without a file", row.qualified_name),
    };
    let modifiers = of(&children.modifiers, row.id)
        .iter()
        .map(|m| m.source_keyword.clone())
        .collect();
    Ok(Symbol {
        id: row.qualified_name.clone(),
        kind: from_word(&row.source_kind)?,
        name: row.name.clone(),
        parent: row.parent_name.clone(),
        visibility: from_word(&row.source_visibility)?,
        modifiers,
        type_params: type_params(children, row.id)?,
        supertypes: supertypes(children, row.id)?,
        signature: children.signature(row.id)?,
        ty: children.optional_type(row.type_id)?,
        value: row.value.clone(),
        deprecated: deprecation(row),
        internal: row.internal,
        docs: row.docs.clone(),
        annotations,
        location,
        ext,
    })
}
