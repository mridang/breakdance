//! Pass one: assigns the stable id of every reflection and signature.

use super::*;

impl<'a> Ctx<'a> {
    pub(crate) fn unique(&mut self, id: String) -> String {
        if self.used.insert(id.clone()) {
            return id;
        }
        (2..)
            .map(|n| format!("{id}~{n}"))
            .find(|c| self.used.insert(c.clone()))
            .unwrap_or(id)
    }

    /// Pass 1: assign stable ids to every reflection and signature.
    pub(crate) fn index(&mut self, node: &'a Value, parent: Option<(&str, u64)>) {
        let k = kind_of(node);
        if !matches!(
            k,
            MODULE
                | NAMESPACE
                | ENUM
                | ENUM_MEMBER
                | VARIABLE
                | FUNCTION
                | CLASS
                | INTERFACE
                | CONSTRUCTOR
                | PROPERTY
                | METHOD
                | ACCESSOR
                | TYPE_ALIAS
        ) {
            return;
        }
        if let Some(i) = id_of(node) {
            self.nodes.insert(i, node);
        }
        let path = child_path(parent, name_of(node), node);
        let sigs = list(node, "signatures");
        let uid;
        if matches!(k, FUNCTION | METHOD | CONSTRUCTOR) && !sigs.is_empty() {
            let mut first = None;
            for s in sigs {
                let sid = self.unique(callable_id(&path, s));
                first.get_or_insert_with(|| sid.clone());
                if let Some(i) = id_of(s) {
                    self.sig.insert(i, sid);
                }
            }
            uid = first.unwrap_or(path);
            if let Some(i) = id_of(node) {
                self.refl.insert(i, uid.clone());
            }
        } else {
            uid = self.unique(path);
            self.paths.insert(uid.clone());
            if let Some(i) = id_of(node) {
                self.refl.insert(i, uid.clone());
            }
            for key in ["getSignature", "setSignature"] {
                if let Some(i) = node.get(key).and_then(id_of) {
                    self.sig.insert(i, uid.clone());
                }
            }
            if matches!(k, CLASS | INTERFACE) {
                for s in sigs {
                    let sid = self.unique(callable_id(&format!("{uid}#()"), s));
                    if let Some(i) = id_of(s) {
                        self.sig.insert(i, sid);
                    }
                }
                for s in list(node, "indexSignatures") {
                    let sid = self.unique(format!("{uid}#[{}]", param_key(s)));
                    if let Some(i) = id_of(s) {
                        self.sig.insert(i, sid);
                    }
                }
            }
        }
        for c in list(node, "children") {
            self.index(c, Some((&uid, k)));
        }
    }
}
