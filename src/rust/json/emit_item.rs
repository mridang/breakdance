//! Rustdoc JSON conversion of emit_item.

use serde_json::{Value, json};

use super::*;

impl Ctx<'_> {
    pub(crate) fn emit_item(
        &self,
        id: u64,
        root_id: u64,
        top: &serde_json::Map<String, Value>,
        out: &mut Out,
    ) {
        let item = self.index[&id];
        let cid = self.canon[&id].clone();
        let (k, inner) = item_kind(item);
        let name = cid.rsplit("::").next().unwrap_or(&cid).to_string();
        let name = if id == root_id {
            self.crate_name.clone()
        } else {
            name
        };
        let parent = self.container_id(id);
        let reexports = self.reexported_as(id);
        let mut sym = match k {
            "module" => self.emit_module(id, root_id, top, item, &cid, &name, parent),
            "struct" | "union" => self.emit_struct(out, item, inner, k, &cid, &name, parent),
            "enum" => self.emit_enum(out, item, inner, &cid, &name, parent),
            "trait" | "trait_alias" => self.emit_trait(out, item, inner, k, &cid, &name, parent),
            "function" => self.function_symbol(item, inner, cid.clone(), parent, false, None),
            "constant" => self.emit_constant(item, inner, &cid, &name, parent),
            "static" => self.emit_static(item, inner, &cid, &name, parent),
            "type_alias" => self.emit_type_alias(item, inner, &cid, &name, parent),
            "macro" => self.emit_macro(item, inner, &cid, &name, parent),
            "proc_macro" => self.emit_proc_macro(item, inner, &cid, &name, parent),
            other => {
                self.note(Some(cid.clone()), format!("unmapped item kind `{other}`"));
                return;
            }
        };
        if !reexports.is_empty() {
            sym.ext.insert("reexported_as".into(), json!(reexports));
        }
        out.syms.push(sym);
    }
}
