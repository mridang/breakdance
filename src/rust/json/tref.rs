//! Rustdoc JSON conversion of tref, bound_args, bound_tref, abi_name and others.

use crate::model::{Origin, TypeParam, TypeRef};
use serde_json::Value;
use std::collections::BTreeMap;

use super::*;

impl Ctx<'_> {
    pub(crate) fn tref(&self, ty: &Value) -> TypeRef {
        let text = self.render_type(ty);
        let Some((k, v)) = tagged(ty) else {
            return TypeRef::text(text);
        };
        let mut t = TypeRef::text(text);
        match k {
            "primitive" => {
                t.origin = Origin::Builtin;
                t.nullable = Some(false);
            }
            "resolved_path" => return self.path_tref(v),
            "borrowed_ref" | "raw_pointer" | "array" => {
                t.args = vec![self.tref(&v["type"])];
                t.nullable = Some(false);
            }
            "slice" => t.args = vec![self.tref(v)],
            "tuple" => {
                t.args = v
                    .as_array()
                    .map(|a| a.iter().map(|x| self.tref(x)).collect())
                    .unwrap_or_default();
                t.nullable = Some(false);
            }
            "impl_trait" => t.args = self.bound_args(v),
            "dyn_trait" => {
                t.args = v["traits"]
                    .as_array()
                    .map(|a| a.iter().map(|p| self.path_tref(&p["trait"])).collect())
                    .unwrap_or_default();
            }
            "pat" => return self.tref(&v["type"]),
            "generic" if st(v) != "Self" => t.origin = Origin::TypeParam,
            _ => {}
        }
        t
    }

    pub(crate) fn bound_args(&self, bs: &Value) -> Vec<TypeRef> {
        bs.as_array()
            .map(|a| a.iter().map(|b| self.bound_tref(b)).collect())
            .unwrap_or_default()
    }

    pub(crate) fn bound_tref(&self, b: &Value) -> TypeRef {
        let text = self.render_bound(b);
        if let Some(("trait_bound", tb)) = tagged(b) {
            let mut t = self.path_tref(&tb["trait"]);
            t.text = text;
            return t;
        }
        TypeRef::text(text)
    }
}

pub(crate) fn abi_name(v: &Value) -> String {
    let raw = match v {
        Value::String(s) => s.clone(),
        other => tagged(other)
            .map(|(k, _)| k.to_string())
            .unwrap_or_else(|| "rust".into()),
    };
    raw.to_lowercase()
}

pub(crate) struct GenericsOut {
    pub(crate) params: Vec<TypeParam>,
    pub(crate) where_rest: Vec<String>,
    pub(crate) consts: BTreeMap<String, String>,
}
