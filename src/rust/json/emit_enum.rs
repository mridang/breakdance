//! Rustdoc JSON conversion of the `emit_enum` item kind.

use crate::model::{Kind, Supertype, Symbol};
use serde_json::{Value, json};

use super::*;

impl Ctx<'_> {
    /// Builds the symbol of a `enum` item.
    pub(crate) fn emit_enum(
        &self,
        out: &mut Out,
        item: &Value,
        inner: &Value,
        cid: &String,
        name: &String,
        parent: Option<String>,
    ) -> Symbol {
        let mut s = self.base(item, cid.clone(), Kind::Enum, &name, parent);
        self.apply_generics(&mut s, &inner["generics"]);
        if inner["has_stripped_variants"].as_bool() == Some(true) {
            s.ext.insert("has_stripped_variants".into(), json!(true));
        }
        let mut vnames = vec![];
        for vid in inner["variants"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
        {
            if let Some(n) = self.emit_variant(vid, &cid, out) {
                vnames.push(n);
            }
        }
        s.ext.insert("variants".into(), json!(vnames));
        s
    }

    /// Builds the symbol of a `trait` item.
    pub(crate) fn emit_trait(
        &self,
        out: &mut Out,
        item: &Value,
        inner: &Value,
        k: &str,
        cid: &String,
        name: &String,
        parent: Option<String>,
    ) -> Symbol {
        let mut s = self.base(item, cid.clone(), Kind::Trait, &name, parent);
        self.apply_generics(&mut s, &inner["generics"]);
        if k == "trait_alias" {
            s.ext.insert("rust_kind".into(), json!("trait_alias"));
            s.kind = Kind::TypeAlias;
        }
        for b in inner["bounds"].as_array().into_iter().flatten() {
            s.supertypes.push(Supertype {
                relation: "extends".into(),
                ty: self.bound_tref(b),
            });
        }
        self.self_bounds_as_supertypes(&inner["generics"], &mut s);
        if inner["is_unsafe"].as_bool() == Some(true) {
            s.modifiers.push("unsafe".into());
        }
        if inner["is_auto"].as_bool() == Some(true) {
            s.modifiers.push("auto".into());
        }
        if let Some(d) = inner["is_dyn_compatible"].as_bool() {
            s.ext.insert("dyn_compatible".into(), json!(d));
        }
        for mid in inner["items"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
        {
            if let Some(m) = self.assoc_symbol(mid, &cid, true, None) {
                out.syms.push(m);
            }
        }
        s
    }
}
