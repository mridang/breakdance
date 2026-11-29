//! Rustdoc JSON conversion of a trait impl: its supertype entry and the impl record of the owner.

use crate::model::Supertype;
use serde_json::{Value, json};
use std::collections::BTreeMap;

use super::*;

impl Ctx<'_> {
    pub(crate) fn emit_trait_impl(
        &self,
        out: &mut Out,
        item: &Value,
        imp: &Value,
        owner: String,
        item_ids: Vec<u64>,
        tt: String,
        generics_text: String,
        wheres: Vec<String>,
    ) {
        let negative = imp["is_negative"].as_bool() == Some(true);
        let mut assoc = BTreeMap::new();
        let mut methods = vec![];
        for mid in item_ids {
            let Some(m) = self.index.get(&mid) else {
                continue;
            };
            let (mk, mi) = item_kind(m);
            let n = st(&m["name"]).to_string();
            match mk {
                "assoc_type" => {
                    assoc.insert(n, self.render_type(&mi["type"]));
                }
                "assoc_const" => {
                    assoc.insert(n, st(&mi["value"]).to_string());
                }
                "function" => methods.push(n),
                _ => {}
            }
        }
        methods.sort();
        let derived = item["attrs"].as_array().is_some_and(|a| {
            a.iter()
                .any(|x| x.as_str() == Some("automatically_derived"))
        });
        let acc = out.acc.entry(owner).or_default();
        acc.supertypes.push(Supertype {
            relation: if negative {
                "not_implements"
            } else {
                "implements"
            }
            .into(),
            ty: self.path_tref(&imp["trait"]),
        });
        acc.impls.push(json!({
            "trait": tt,
            "generics": generics_text,
            "where": wheres,
            "negative": negative,
            "unsafe": imp["is_unsafe"].as_bool() == Some(true),
            "derived": derived,
            "assoc": assoc,
            "methods": methods,
        }));
    }
}
