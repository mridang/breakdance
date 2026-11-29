//! Rustdoc JSON conversion of the where-clause predicates of a generics list.

use crate::model::{TypeParam, TypeRef};
use serde_json::Value;
use std::collections::BTreeSet;

use super::*;

impl Ctx<'_> {
    pub(crate) fn where_rest(&self, g: &Value, params: &mut Vec<TypeParam>) -> Vec<String> {
        let mut where_rest = vec![];
        if let Some(preds) = g["where_predicates"].as_array() {
            for pr in preds {
                let Some((k, v)) = tagged(pr) else { continue };
                match k {
                    "bound_predicate" => {
                        let plain = v["generic_params"].as_array().is_none_or(|a| a.is_empty());
                        let target = tagged(&v["type"])
                            .filter(|(k, _)| *k == "generic")
                            .map(|(_, n)| st(n));
                        let slot = target
                            .filter(|_| plain)
                            .and_then(|n| params.iter_mut().find(|p| p.name == n));
                        if let Some(slot) = slot {
                            slot.bounds.extend(self.bound_args(&v["bounds"]));
                            let mut seen = BTreeSet::new();
                            slot.bounds.retain(|b| seen.insert(b.text.clone()));
                        } else {
                            where_rest.push(format!(
                                "{}{}: {}",
                                self.render_hrtb(&v["generic_params"]),
                                self.render_type(&v["type"]),
                                self.render_bounds(&v["bounds"])
                            ));
                        }
                    }
                    "lifetime_predicate" => {
                        let lt = st(&v["lifetime"]);
                        let outl: Vec<TypeRef> = v["outlives"]
                            .as_array()
                            .map(|a| a.iter().map(|l| TypeRef::text(st(l))).collect())
                            .unwrap_or_default();
                        if let Some(slot) = params.iter_mut().find(|p| p.name == lt) {
                            slot.bounds.extend(outl);
                            let mut seen = BTreeSet::new();
                            slot.bounds.retain(|b| seen.insert(b.text.clone()));
                        } else {
                            let o: Vec<&str> = outl.iter().map(|t| t.text.as_str()).collect();
                            where_rest.push(format!("{lt}: {}", o.join(" + ")));
                        }
                    }
                    "eq_predicate" => where_rest.push(format!(
                        "{} == {}",
                        self.render_type(&v["lhs"]),
                        self.render_term(&v["rhs"])
                    )),
                    _ => {
                        self.unknown("where predicate", pr);
                    }
                }
            }
        }
        where_rest
    }
}
