//! Emits the property symbol of a get/set accessor pair, with its accessor kind and readonly flag.

use super::*;

impl<'a> Ctx<'a> {
    /// Emits one property symbol for an accessor node, from its getter and setter signatures.
    pub(crate) fn emit_accessor(
        &mut self,
        node: &'a Value,
        pid: Option<&str>,
        (path, name): (&str, &str),
        is_alias: bool,
    ) -> String {
        let id = self.id_for(node, path, is_alias);
        let uid = id.clone();
        self.cur = Some(id.clone());
        let (g, st_) = (node.get("getSignature"), node.get("setSignature"));
        let mut s = self.base(id, Kind::Property, name, pid, node, g.or(st_));
        Self::raw(&mut s, node, None);
        for c in [
            node.get("comment"),
            g.and_then(|x| x.get("comment")),
            st_.and_then(|x| x.get("comment")),
        ] {
            self.comment(&mut s, c);
        }
        let ty = g.and_then(|x| x.get("type")).or_else(|| {
            st_.and_then(|x| list(x, "parameters").first())
                .and_then(|p| p.get("type"))
        });
        s.ty = ty.map(|t| self.tr(t));
        if st_.is_none() && !s.modifiers.iter().any(|m| m == "readonly") {
            s.modifiers.push("readonly".into());
        }
        let acc = match (g.is_some(), st_.is_some()) {
            (true, true) => "get/set",
            (true, false) => "get",
            _ => "set",
        };
        s.ext.insert("accessor".into(), json!(acc));
        self.out.push(s);
        uid
    }
}
