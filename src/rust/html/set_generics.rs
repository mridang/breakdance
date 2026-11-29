//! Rustdoc HTML conversion of set_generics, where_pairs, Generic.

use super::*;
use crate::model::{Symbol, TypeParam};
use serde_json::{Value, json};

/// Adds declared generics to `sym`. Where-clauses on a declared parameter merge into its
/// bounds, the rest go to `ext["where"]`, and const parameter types to `ext["const_params"]`.
pub(crate) fn set_generics(sym: &mut Symbol, gs: &[Generic], wheres: &str, sc: &Scope) {
    let mut consts = serde_json::Map::new();
    for g in gs {
        if let Some(ty) = &g.konst {
            consts.insert(g.name.clone(), json!(ty));
        }
        sym.type_params.push(TypeParam {
            name: g.name.clone(),
            bounds: g.bounds.iter().map(|b| type_ref(b, sc)).collect(),
            variance: None,
            default: g.default.as_deref().map(|d| type_ref(d, sc)),
        });
    }
    let mut rest = vec![];
    for (lhs, bounds) in where_pairs(wheres) {
        match sym.type_params.iter_mut().find(|t| t.name == lhs) {
            Some(tp) => {
                for b in bounds {
                    let r = type_ref(&b, sc);
                    if !tp.bounds.iter().any(|x| x.text == r.text) {
                        tp.bounds.push(r);
                    }
                }
            }
            None => rest.push(format!("{lhs}: {}", bounds.join(" + "))),
        }
    }
    if !consts.is_empty() {
        sym.ext.insert("const_params".into(), Value::Object(consts));
    }
    if !rest.is_empty() {
        sym.ext.insert("where".into(), json!(rest));
    }
}

pub(crate) fn where_pairs(wheres: &str) -> Vec<(String, Vec<String>)> {
    let t = wheres.trim();
    let body = t.strip_prefix("where").unwrap_or(t);
    split_top(body, ',')
        .iter()
        .filter_map(|p| {
            let (lhs, rhs) = split_colon(p)?;
            Some((lhs, split_top(&rhs, '+')))
        })
        .collect()
}

pub(crate) struct Generic {
    pub(crate) name: String,
    pub(crate) bounds: Vec<String>,
    pub(crate) default: Option<String>,
    /// Type of a const parameter.
    pub(crate) konst: Option<String>,
}
