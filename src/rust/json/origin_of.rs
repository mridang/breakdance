//! Rustdoc JSON conversion of origin_of, path_tref.

use crate::model::{Origin, TypeRef};
use serde_json::Value;

use super::*;

impl Ctx<'_> {
    pub(crate) fn origin_of(&self, id: Option<u64>, written: &str) -> (Origin, Option<String>) {
        let Some(id) = id else {
            return (Origin::Unknown, None);
        };
        let Some(p) = self.paths.get(&id) else {
            let local_item = self
                .index
                .get(&id)
                .is_some_and(|i| i["crate_id"].as_u64() == Some(0));
            let first = written.split("::").next().unwrap_or("");
            let local_path =
                matches!(first, "crate" | "self" | "super") || first == self.crate_name;
            return if local_item || local_path {
                (Origin::Internal, None)
            } else {
                (Origin::Unknown, None)
            };
        };
        let full = p["path"]
            .as_array()
            .map(|a| a.iter().map(st).collect::<Vec<_>>().join("::"));
        let cid = p["crate_id"].as_u64().unwrap_or(u64::MAX);
        if cid == 0 {
            return (Origin::Internal, self.canon.get(&id).cloned());
        }
        let name = self.crates.get(&cid).map(String::as_str).unwrap_or("");
        if BUILTIN_CRATES.contains(&name) {
            (Origin::Builtin, full)
        } else if name.is_empty() {
            (Origin::Unknown, full)
        } else {
            (Origin::External, full)
        }
    }

    pub(crate) fn path_tref(&self, p: &Value) -> TypeRef {
        let (origin, target) = self.origin_of(p["id"].as_u64(), st(&p["path"]));
        let mut args = vec![];
        match tagged(&p["args"]) {
            Some(("angle_bracketed", v)) => {
                if let Some(a) = v["args"].as_array() {
                    for g in a {
                        if let Some(t) = g.get("type") {
                            args.push(self.tref(t));
                        }
                    }
                }
            }
            Some(("parenthesized", v)) => {
                if let Some(a) = v["inputs"].as_array() {
                    args.extend(a.iter().map(|t| self.tref(t)));
                }
                if !v["output"].is_null() {
                    args.push(self.tref(&v["output"]));
                }
            }
            _ => {}
        }
        let nullable = (target.as_deref() == Some("core::option::Option")).then_some(true);
        TypeRef {
            text: self.render_path(p),
            origin,
            target,
            args,
            nullable,
        }
    }
}
