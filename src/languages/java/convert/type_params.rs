//! Type parameters of a type or method, and the type variables in scope at a position.

use super::context::Ctx;
use super::type_ref::parse_type;
use crate::languages::java::dump::JTypeParam;
use crate::model::TypeParam;
use std::collections::BTreeMap;

pub(crate) fn type_params(ps: &[JTypeParam], cx: &Ctx) -> Vec<TypeParam> {
    ps.iter()
        .map(|p| TypeParam {
            name: p.name.clone(),
            bounds: p
                .bounds
                .iter()
                .filter(|b| b.as_str() != "java.lang.Object")
                .map(|b| parse_type(b, cx, false))
                .collect(),
            variance: None,
            default: None,
        })
        .collect()
}

/// Type parameters in scope for a type: its own and those of every enclosing type in the dump.
pub(crate) fn scope_vars(qn: &str, decl: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = qn;
    loop {
        if let Some(vars) = decl.get(rest) {
            out.extend(vars.iter().cloned());
        }
        match rest.rsplit_once('.') {
            Some((outer, _)) => rest = outer,
            None => break,
        }
    }
    out
}
