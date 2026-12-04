//! Builds the symbol of a function, method, constructor or property, with its decorators and
//! modifiers.

use super::*;

impl<'a> Ctx<'a> {
    /// Builds the symbol of one callable: its kind from its labels and decorators, its modifiers,
    /// its
    /// type parameters, deprecation and, for a function, its signature.
    pub(super) fn function_symbol(
        &mut self,
        path: &str,
        node: &Value,
        parent: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
    ) -> Symbol {
        let in_class = matches!(cx, MemberCx::Class { .. });
        self.tparams.push(tparam_names(node));
        let name = last_seg(path);
        let lbl = labels(node);
        let decs = self.decorators(node);
        let dec_names = self.decorator_names(&decs);
        let has = |n: &str| dec_names.iter().any(|d| d == n);
        let is_property = lbl.contains(&"property") || has("property") || has("cached_property");
        let kind = if is_property {
            Kind::Property
        } else if in_class && name == "__init__" {
            Kind::Constructor
        } else if in_class {
            Kind::Method
        } else {
            Kind::Function
        };
        let mut s = base_symbol(path, kind, node, parent, public);
        for d in &decs {
            let t = self.text(d);
            s.annotations.push(t);
        }
        add_modifiers(&mut s, &lbl, &dec_names);
        s.type_params = self.type_params(scope, node);
        s.deprecated = self.deprecation(&decs, s.docs.as_deref());
        if has("overload") {
            self.unresolved.push(Unresolved {
                symbol: Some(path.to_string()),
                reason: "@overload stubs are collapsed by griffe; overload set not recoverable"
                    .into(),
            });
        }
        if dec_names.iter().any(|d| d == "setter") {
            s.ext.insert("has_setter".into(), Value::Bool(true));
        }
        let returns = self.type_ref(scope, &node["returns"]);
        if is_property {
            s.ty = returns;
        } else {
            let drop_first = in_class && !s.modifiers.iter().any(|m| m == "static");
            s.signature = Some(self.signature(scope, node, drop_first, returns));
        }
        put_labels(&mut s, node);
        self.tparams.pop();
        s
    }

    /// The decorator names of a symbol: the last segment of each decorator, a call reduced to its
    /// callee.
    pub(super) fn decorator_names(&mut self, decs: &[Value]) -> Vec<String> {
        decs.iter()
            .map(|d| {
                let f = if d.get("cls").and_then(Value::as_str) == Some("ExprCall") {
                    d["function"].clone()
                } else {
                    d.clone()
                };
                last_seg(&self.text(&f)).to_string()
            })
            .collect()
    }
}
