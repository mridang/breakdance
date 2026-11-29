//! Emits a class symbol with its bases, its members and its inherited members.

use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn emit_class(
        &mut self,
        path: &str,
        node: &'a Value,
        parent: &str,
        scope: &str,
        public: bool,
    ) {
        self.tparams.push(tparam_names(node));
        let kind = self.class_kind(node, scope, 0);
        let mut s = base_symbol(path, kind, node, parent, public);
        s.type_params = self.type_params(scope, node);
        let decs = self.decorators(node);
        for d in &decs {
            let t = self.text(d);
            s.annotations.push(t);
        }
        s.deprecated = self.deprecation(&decs, s.docs.as_deref());
        if has_dec(self, &decs, "final") {
            s.modifiers.push("final".into());
        }
        if has_dec(self, &decs, "dataclass") || labels(node).contains(&"dataclass") {
            s.modifiers.push("dataclass".into());
        }
        let bases = node
            .get("bases")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for b in &bases {
            let relation = if b.get("cls").and_then(Value::as_str) == Some("ExprKeyword") {
                "metaclass"
            } else {
                "extends"
            };
            let target = if relation == "metaclass" {
                b["value"].clone()
            } else {
                b.clone()
            };
            if let Some(t) = self.type_ref(scope, &target) {
                s.supertypes.push(Supertype {
                    relation: relation.into(),
                    ty: t,
                });
            }
        }
        s.modifiers.sort();
        s.modifiers.dedup();
        put_labels(&mut s, node);
        stash(&mut s, node);
        self.out.push(s);

        let is_enum = kind == Kind::Enum;
        let mut seen: BTreeSet<String> = BTreeSet::new();
        if let Some(m) = members(node) {
            for (n, c) in m {
                seen.insert(n.clone());
                let cpath = format!("{path}.{n}");
                let member_public = public && !underscore_private(n) && !(kind_of(c) == "alias");
                let cx = MemberCx::Class {
                    enum_class: is_enum,
                };
                self.emit_member(&cpath, c, path, scope, member_public, cx);
            }
        }
        let mut visited: BTreeSet<String> = BTreeSet::new();
        visited.insert(path.to_string());
        self.inherit(
            path,
            node,
            scope,
            public,
            is_enum,
            &mut seen,
            &mut visited,
            0,
        );
        self.tparams.pop();
    }
}
