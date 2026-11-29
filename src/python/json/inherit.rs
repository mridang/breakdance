//! Materialises the public members a class inherits from bases inside the dump.

use super::*;

impl<'a> Ctx<'a> {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn inherit(
        &mut self,
        class_path: &str,
        node: &Value,
        scope: &str,
        public: bool,
        is_enum: bool,
        seen: &mut BTreeSet<String>,
        visited: &mut BTreeSet<String>,
        depth: u32,
    ) {
        if depth > 16 {
            return;
        }
        let bases = node
            .get("bases")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for b in &bases {
            if b.get("cls").and_then(Value::as_str) == Some("ExprKeyword") {
                continue;
            }
            let bt = self.text(b.get("left").unwrap_or(b));
            let Some(resolved) = self.resolve_name(scope, &bt) else {
                continue;
            };
            let Some(bn) = self.index.get(&resolved).copied() else {
                continue;
            };
            if kind_of(bn) != "class" || !visited.insert(resolved.clone()) {
                continue;
            }
            let bscope = self.module_of(&resolved);
            if let Some(m) = members(bn) {
                for (n, c) in m {
                    let k = kind_of(c);
                    if seen.contains(n) || !(k == "function" || k == "attribute") {
                        continue;
                    }
                    if underscore_private(n) || (is_dunder(n) && n != "__init__") {
                        continue;
                    }
                    seen.insert(n.clone());
                    let cpath = format!("{class_path}.{n}");
                    let start = self.out.len();
                    let cx = MemberCx::Class {
                        enum_class: is_enum,
                    };
                    self.tparams.push(tparam_names(bn));
                    self.emit_member(&cpath, c, class_path, &bscope, public, cx);
                    self.tparams.pop();
                    for s in &mut self.out[start..] {
                        s.ext.insert(
                            "inherited_from".into(),
                            Value::from(format!("{resolved}.{n}")),
                        );
                    }
                }
            }
            self.inherit(
                class_path,
                bn,
                &bscope,
                public,
                is_enum,
                seen,
                visited,
                depth + 1,
            );
        }
    }
}
