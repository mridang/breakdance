//! Member emission, the id lookup for a node, and re-export stubs.

use super::*;

impl<'a> Ctx<'a> {
    pub(crate) fn id_for(&mut self, node: &Value, path: &str, is_alias: bool) -> String {
        if is_alias {
            return self.unique(path.to_string());
        }
        id_of(node)
            .and_then(|i| self.refl.get(&i).cloned())
            .unwrap_or_else(|| path.to_string())
    }

    /// Call signatures and index signatures declared on a class/interface.
    pub(crate) fn emit_members(&mut self, node: &Value, k: u64, uid: &str) {
        if !matches!(k, CLASS | INTERFACE) {
            return;
        }
        for sg in list(node, "signatures") {
            let id = id_of(sg)
                .and_then(|i| self.sig.get(&i).cloned())
                .unwrap_or_else(|| callable_id(&format!("{uid}#()"), sg));
            self.cur = Some(id.clone());
            let (kind, name) = if kind_of(sg) == CONSTRUCTOR_SIGNATURE {
                (Kind::Constructor, "new()")
            } else {
                (Kind::Method, "()")
            };
            let mut s = self.base(id, kind, name, Some(uid), node, Some(sg));
            s.modifiers.retain(|m| m != "abstract");
            if let Some(m) = sg.as_object() {
                for (k, v) in m {
                    s.ext.entry(k.clone()).or_insert_with(|| v.clone());
                }
            }
            self.comment(&mut s, sg.get("comment"));
            s.type_params = self.tparams(sg);
            s.signature = Some(self.signature(sg));
            s.ext.insert("call_signature".into(), json!(true));
            self.out.push(s);
        }
        for sg in list(node, "indexSignatures") {
            let id = id_of(sg)
                .and_then(|i| self.sig.get(&i).cloned())
                .unwrap_or_else(|| format!("{uid}#[{}]", param_key(sg)));
            self.cur = Some(id.clone());
            let mut s = self.base(
                id,
                Kind::Other,
                &format!("[{}]", params_text(sg)),
                Some(uid),
                sg,
                None,
            );
            Self::raw(&mut s, sg, None);
            self.comment(&mut s, sg.get("comment"));
            s.ty = sg.get("type").map(|t| self.tr(t));
            s.ext.insert("ts_kind".into(), json!("index_signature"));
            self.out.push(s);
        }
    }

    pub(crate) fn emit_reference(
        &mut self,
        node: &'a Value,
        parent: Option<(&str, u64)>,
        name: &str,
    ) {
        let target = node
            .get("target")
            .and_then(Value::as_i64)
            .and_then(|t| self.nodes.get(&t).copied());
        let Some(t) = target else {
            let path = child_path(parent, name, node);
            self.unresolved.push(Unresolved {
                symbol: Some(path),
                reason: "re-export target not found in the dump".into(),
            });
            return;
        };
        let origin = node
            .get("target")
            .and_then(Value::as_i64)
            .and_then(|i| self.refl.get(&i).cloned());
        let start = self.out.len();
        self.emit(t, parent, false, Some(name));
        for s in &mut self.out[start..] {
            s.ext.insert("reference".into(), node.clone());
            s.ext.insert("reexport_of".into(), json!(origin));
        }
    }
}
