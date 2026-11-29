//! Builds the symbol of an import alias, which points at its resolved target.

use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn alias_symbol(
        &mut self,
        path: &str,
        node: &Value,
        parent: &str,
        public: bool,
    ) -> Symbol {
        let name = last_seg(path);
        let raw = node
            .get("target_path")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let resolved = self.resolve_path(&raw);
        let target = self.index.get(&resolved).copied();
        let kind = match target.map(kind_of) {
            Some("class") => {
                let t = target.unwrap();
                let sc = self.module_of(&resolved);
                self.class_kind(t, &sc, 0)
            }
            Some("function") => Kind::Function,
            Some("attribute") => Kind::Variable,
            Some("module") => Kind::Package,
            _ => Kind::Other,
        };
        let mut s = Symbol::new(path, kind, name);
        s.parent = Some(parent.to_string());
        s.visibility = vis(public);
        s.internal = underscore_private(name);
        s.ext
            .insert("alias_of".into(), Value::from(resolved.clone()));
        if resolved != raw {
            s.ext.insert("alias_target".into(), Value::from(raw));
        }
        if target.is_none() {
            let root = resolved.split('.').next().unwrap_or("");
            let origin = if self.is_own(root) {
                "internal"
            } else if STDLIB.contains(&root) {
                "builtin"
            } else {
                "external"
            };
            s.ext.insert("target_origin".into(), Value::from(origin));
            if public {
                self.unresolved.push(Unresolved {
                    symbol: Some(path.to_string()),
                    reason: format!(
                        "public alias targets `{resolved}` outside the dump; kind unknown"
                    ),
                });
            }
        }
        s
    }
}
