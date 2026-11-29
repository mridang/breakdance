//! Emits the callable symbols of a function, method or constructor node, one per signature.

use super::*;

impl<'a> Ctx<'a> {
    /// Emits one symbol per signature of a callable node (or one for a node with no signature), and
    /// returns the id of the last one, which is the id its children hang from.
    pub(crate) fn emit_callables(
        &mut self,
        node: &'a Value,
        (pid, in_interface): (Option<&str>, bool),
        (path, name): (&str, &str),
        is_alias: bool,
    ) -> String {
        let k = kind_of(node);
        let mut uid = path.to_string();
        let kind = match k {
            FUNCTION => Kind::Function,
            METHOD => Kind::Method,
            _ => Kind::Constructor,
        };
        let sigs = list(node, "signatures");
        if sigs.is_empty() {
            let id = self.id_for(node, path, is_alias);
            uid = id.clone();
            let mut s = self.base(id, kind, name, pid, node, None);
            Self::raw(&mut s, node, None);
            self.comment(&mut s, node.get("comment"));
            self.out.push(s);
        }
        for sg in sigs {
            let id = if is_alias {
                self.unique(callable_id(path, sg))
            } else {
                id_of(sg)
                    .and_then(|i| self.sig.get(&i).cloned())
                    .unwrap_or_else(|| callable_id(path, sg))
            };
            uid = id.clone();
            self.cur = Some(id.clone());
            let mut s = self.base(id, kind, name, pid, node, Some(sg));
            Self::raw(&mut s, node, Some(sg));
            self.comment(&mut s, node.get("comment"));
            self.comment(&mut s, sg.get("comment"));
            s.type_params = self.tparams(sg);
            s.signature = Some(self.signature(sg));
            if k == CONSTRUCTOR && in_interface {
                s.ext.insert("construct_signature".into(), json!(true));
            }
            self.out.push(s);
        }
        uid
    }
}
