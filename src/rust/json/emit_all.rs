//! Rustdoc JSON conversion of emit_all, report_unreachable, is_toplevel_kind.

use crate::model::{Kind, Symbol, TypeRef, Visibility};
use serde_json::{Value, json};

use super::*;

impl Ctx<'_> {
    pub(crate) fn emit_all(
        &self,
        root_id: u64,
        top: &serde_json::Map<String, Value>,
        out: &mut Out,
    ) {
        let ids: Vec<u64> = self.canon.keys().copied().collect();
        for id in ids {
            self.emit_item(id, root_id, top, out);
        }
        for (path, container, target) in &self.ext_reexports {
            let p = self.paths[target];
            let full: Vec<&str> = p["path"]
                .as_array()
                .map(|a| a.iter().map(st).collect())
                .unwrap_or_default();
            let name = path.rsplit("::").next().unwrap_or(path);
            let mut s = Symbol::new(path.clone(), Kind::Other, name);
            s.visibility = Visibility::Public;
            s.parent = self.canon.get(container).cloned();
            let (origin, _) = self.origin_of(Some(*target), &full.join("::"));
            let mut t = TypeRef::text(full.join("::"));
            t.origin = origin;
            t.target = Some(full.join("::"));
            s.ty = Some(t);
            s.ext.insert("reexport_of".into(), json!(full.join("::")));
            s.ext.insert("rust_kind".into(), json!(st(&p["kind"])));
            out.syms.push(s);
        }
        self.emit_impls(out);
        self.report_unreachable();
    }

    pub(crate) fn report_unreachable(&self) {
        for (id, item) in &self.index {
            if item["crate_id"].as_u64() != Some(0) || self.canon.contains_key(id) {
                continue;
            }
            let (k, _) = item_kind(item);
            if matches!(
                k,
                "struct"
                    | "enum"
                    | "union"
                    | "trait"
                    | "trait_alias"
                    | "function"
                    | "constant"
                    | "static"
                    | "type_alias"
                    | "macro"
                    | "proc_macro"
                    | "module"
            ) && is_public(item)
                && !self.reach.contains_key(id)
                && self.is_toplevel_kind(*id)
            {
                self.note(
                    None,
                    format!(
                        "public {k} `{}` is not reachable by any public path (private-in-public); not emitted",
                        item["name"].as_str().unwrap_or("?")
                    ),
                );
            }
        }
    }

    /// True for items that live in a module namespace (not impl/trait members).
    pub(crate) fn is_toplevel_kind(&self, id: u64) -> bool {
        self.paths
            .get(&id)
            .is_some_and(|p| p["crate_id"].as_u64() == Some(0))
    }
}
