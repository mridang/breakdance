//! Rustdoc JSON conversion of assoc_symbol.

use crate::model::{Kind, Symbol};
use serde_json::json;

use super::*;

impl Ctx<'_> {
    /// Emit an associated const / assoc type / function belonging to a trait or inherent impl.
    pub(crate) fn assoc_symbol(
        &self,
        mid: u64,
        owner: &str,
        in_trait: bool,
        info: Option<&ImplInfo>,
    ) -> Option<Symbol> {
        let item = self.index.get(&mid)?;
        let (k, inner) = item_kind(item);
        let name = item["name"].as_str()?;
        if !in_trait && !is_public(item) {
            return None;
        }
        let id = format!("{owner}::{name}");
        let parent = Some(owner.to_string());
        let mut s = match k {
            "function" => self.function_symbol(item, inner, id, parent, in_trait, info),
            "assoc_const" => {
                let mut s = self.base(item, id, Kind::Constant, name, parent);
                s.ty = Some(self.tref(&inner["type"]));
                s.value = inner["value"].as_str().map(String::from);
                s
            }
            "assoc_type" => {
                let mut s = self.base(item, id, Kind::TypeAlias, name, parent);
                self.apply_generics(&mut s, &inner["generics"]);
                s.ty = (!inner["type"].is_null()).then(|| self.tref(&inner["type"]));
                if let Some(b) = inner["bounds"].as_array().filter(|b| !b.is_empty()) {
                    let texts: Vec<String> = b.iter().map(|x| self.render_bound(x)).collect();
                    s.ext.insert("assoc_bounds".into(), json!(texts));
                }
                s.ext.insert("rust_kind".into(), json!("assoc_type"));
                s
            }
            _ => {
                self.note(Some(id), format!("unmapped associated item kind `{k}`"));
                return None;
            }
        };
        if let (Some(ii), true) = (info, k != "function") {
            s.ext.insert("impl_for".into(), json!(ii.for_text));
        }
        Some(s)
    }
}
