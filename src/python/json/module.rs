//! Emits modules and their members as symbols, depending on the kind of member.

use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn emit_module(
        &mut self,
        path: &str,
        node: &'a Value,
        parent: Option<&str>,
        public: bool,
    ) {
        let name = last_seg(path).to_string();
        let mut s = Symbol::new(path, Kind::Package, &name);
        s.parent = parent.map(String::from);
        s.visibility = vis(public);
        s.internal = underscore_private(&name);
        s.docs = docs_of(node);
        let exports = self.exports_of(node);
        if let Some(ex) = &exports {
            s.ext.insert("all".into(), Value::from(ex.clone()));
        }
        stash(&mut s, node);
        if let Some(all) = members(node).and_then(|m| m.get("__all__")) {
            s.ext.insert("__all__".into(), all.clone());
        }
        self.out.push(s);
        let Some(m) = members(node) else { return };
        for (n, c) in m {
            if n == "__all__" {
                continue;
            }
            let cpath = format!("{path}.{n}");
            let k = kind_of(c);
            let member_public = if k == "module" {
                !underscore_private(n)
            } else if let Some(ex) = &exports {
                ex.iter().any(|e| e == n)
            } else {
                k != "alias" && !underscore_private(n)
            };
            self.emit_member(
                &cpath,
                c,
                path,
                path,
                public && member_public,
                MemberCx::Module,
            );
        }
    }
    pub(super) fn emit_member(
        &mut self,
        path: &str,
        node: &'a Value,
        parent: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
    ) {
        match kind_of(node) {
            "module" => self.emit_module(path, node, Some(parent), public),
            "class" => self.emit_class(path, node, parent, scope, public),
            "function" => {
                let mut s = self.function_symbol(path, node, parent, scope, public, cx);
                stash(&mut s, node);
                self.out.push(s);
            }
            "attribute" => {
                let mut s = self.attribute_symbol(path, node, parent, scope, public, cx);
                stash(&mut s, node);
                self.out.push(s);
            }
            "type alias" | "type-alias" | "typealias" => {
                let mut s = base_symbol(path, Kind::TypeAlias, node, parent, public);
                self.tparams.push(tparam_names(node));
                s.ty = self.type_ref(scope, &node["value"]);
                s.type_params = self.type_params(scope, node);
                self.tparams.pop();
                stash(&mut s, node);
                self.out.push(s);
            }
            "alias" => {
                let mut s = self.alias_symbol(path, node, parent, public);
                stash(&mut s, node);
                self.out.push(s);
            }
            other => self.unresolved.push(Unresolved {
                symbol: Some(path.to_string()),
                reason: format!("unknown griffe member kind `{other}`"),
            }),
        }
    }
}
