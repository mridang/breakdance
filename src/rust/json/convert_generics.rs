//! Rustdoc JSON conversion of convert_generics.

use crate::model::{TypeParam, TypeRef};
use serde_json::Value;
use std::collections::BTreeMap;

use super::*;

impl Ctx<'_> {
    pub(crate) fn convert_generics(&self, g: &Value) -> GenericsOut {
        let mut params: Vec<TypeParam> = vec![];
        let mut consts = BTreeMap::new();
        if let Some(arr) = g["params"].as_array() {
            for p in arr {
                let name = st(&p["name"]).to_string();
                let Some((k, v)) = tagged(&p["kind"]) else {
                    continue;
                };
                match k {
                    "lifetime" => params.push(TypeParam {
                        name,
                        bounds: v["outlives"]
                            .as_array()
                            .map(|a| a.iter().map(|l| TypeRef::text(st(l))).collect())
                            .unwrap_or_default(),
                        variance: None,
                        default: None,
                    }),
                    "type" => {
                        if v["is_synthetic"].as_bool() == Some(true) {
                            continue;
                        }
                        params.push(TypeParam {
                            name,
                            bounds: self.bound_args(&v["bounds"]),
                            variance: None,
                            default: (!v["default"].is_null()).then(|| self.tref(&v["default"])),
                        });
                    }
                    "const" => {
                        consts.insert(name.clone(), self.render_type(&v["type"]));
                        params.push(TypeParam {
                            name,
                            bounds: vec![],
                            variance: None,
                            default: v["default"].as_str().map(TypeRef::text),
                        });
                    }
                    _ => {
                        self.unknown("generic param", p);
                    }
                }
            }
        }
        let where_rest = self.where_rest(g, &mut params);
        GenericsOut {
            params,
            where_rest,
            consts,
        }
    }
}
