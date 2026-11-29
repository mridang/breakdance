//! Rustdoc JSON conversion of apply_attrs.

use crate::model::Symbol;
use serde_json::{Value, json};

use super::*;

impl Ctx<'_> {
    pub(crate) fn apply_attrs(&self, item: &Value, s: &mut Symbol) {
        let mut other = vec![];
        for a in item["attrs"].as_array().into_iter().flatten() {
            match a {
                Value::String(n) => match n.as_str() {
                    "non_exhaustive" => {
                        s.annotations.push("non_exhaustive".into());
                        s.modifiers.push("non_exhaustive".into());
                    }
                    "automatically_derived" => {}
                    o => s.annotations.push(o.to_string()),
                },
                _ => match tagged(a) {
                    Some(("repr", r)) => s.annotations.push(render_repr(r)),
                    Some(("must_use", r)) => {
                        s.annotations.push("must_use".into());
                        if let Some(reason) = r["reason"].as_str() {
                            s.ext.insert("must_use_reason".into(), json!(reason));
                        }
                    }
                    Some(("export_name", n)) => {
                        s.annotations.push(format!("export_name = \"{}\"", st(n)))
                    }
                    Some(("link_section", n)) => {
                        s.annotations.push(format!("link_section = \"{}\"", st(n)))
                    }
                    Some(("target_feature", t)) => {
                        let f: Vec<&str> = t["enable"]
                            .as_array()
                            .map(|a| a.iter().map(st).collect())
                            .unwrap_or_default();
                        s.annotations
                            .push(format!("target_feature(enable = \"{}\")", f.join(",")));
                    }
                    Some(("other", o)) => other.push(st(o).to_string()),
                    _ => other.push(a.to_string()),
                },
            }
        }
        s.annotations.sort();
        s.annotations.dedup();
        s.modifiers.dedup();
        other.sort();
        if !other.is_empty() {
            s.ext.insert("attrs_other".into(), json!(other));
        }
    }
}
