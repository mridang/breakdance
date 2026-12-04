//! Generic parameters of a symbol: each declared parameter with its bounds, and the constraints
//! that are not plain bounds.

use super::text::norm;
use super::types::make_type;
use crate::languages::swift::dump::{GConstraint, Sym};
use crate::languages::swift::ext;
use crate::model::{Symbol, TypeParam};
use std::collections::{BTreeMap, BTreeSet};

/// Records the generic parameters a symbol declares, each with the conformance and superclass
/// bounds written on it. Constraints that are not such bounds go on `ext["constraints"]`, and the
/// `where` clause of the declaration goes on `ext["where"]`.
pub(crate) fn type_params(
    s: &Sym,
    text: &str,
    lk: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
    sym: &mut Symbol,
) {
    let declared: Vec<String> = s
        .decl
        .iter()
        .filter(|f| f.kind == "genericParameter")
        .map(|f| f.spelling.clone())
        .collect();
    if let Some(g) = &s.generics {
        let mut other: Vec<&GConstraint> = Vec::new();
        for c in &g.constraints {
            let is_decl_param = declared.contains(&c.lhs)
                && matches!(c.kind.as_str(), "conformance" | "superclass");
            if !is_decl_param {
                other.push(c);
            }
        }
        for p in &g.parameters {
            if !declared.contains(&p.name) {
                continue;
            }
            let bounds = g
                .constraints
                .iter()
                .filter(|c| {
                    c.lhs == p.name && matches!(c.kind.as_str(), "conformance" | "superclass")
                })
                .map(|c| make_type(&c.rhs, lk, ids, own))
                .collect();
            sym.type_params.push(TypeParam {
                name: p.name.clone(),
                bounds,
                variance: None,
                default: None,
            });
        }
        if !other.is_empty() {
            sym.ext
                .insert("constraints".into(), ext::constraints(other));
        }
    }
    if let Some(w) = text.find(" where ") {
        sym.ext
            .insert("where".into(), ext::text(&norm(&text[w + 7..])));
    }
}
