//! Emits the symbol of a namespace, enum, variable, class, interface, property or type alias node.

use super::*;

impl<'a> Ctx<'a> {
    /// Emits the symbol of a declaration node. Returns its id, or `None` when the node kind is one
    /// the converter does not map, which is reported as unresolved.
    pub(crate) fn emit_declaration(
        &mut self,
        node: &'a Value,
        pid: Option<&str>,
        (path, name): (&str, &str),
        is_alias: bool,
    ) -> Option<String> {
        let k = kind_of(node);
        let id = self.id_for(node, path, is_alias);
        let uid = id.clone();
        self.cur = Some(id.clone());
        let kind = match k {
            MODULE | NAMESPACE => Kind::Other,
            ENUM => Kind::Enum,
            ENUM_MEMBER => Kind::EnumCase,
            VARIABLE if flag(node, "isConst") => Kind::Constant,
            VARIABLE => Kind::Variable,
            CLASS => Kind::Class,
            INTERFACE => Kind::Interface,
            PROPERTY => Kind::Property,
            TYPE_ALIAS => Kind::TypeAlias,
            _ => {
                self.unresolved.push(Unresolved {
                    symbol: Some(id),
                    reason: format!("unsupported TypeDoc reflection kind {k}"),
                });
                return None;
            }
        };
        let mut s = self.base(id, kind, name, pid, node, None);
        Self::raw(&mut s, node, None);
        self.comment(&mut s, node.get("comment"));
        if matches!(k, MODULE | NAMESPACE) {
            s.ext.insert(
                "ts_kind".into(),
                json!(if k == MODULE { "module" } else { "namespace" }),
            );
        }
        s.type_params = self.tparams(node);
        self.supertypes_of(node, &mut s);
        if k == ENUM_MEMBER {
            s.value = node
                .get("type")
                .map(tt)
                .or_else(|| st(node, "defaultValue").map(String::from));
        } else if matches!(k, VARIABLE | PROPERTY | TYPE_ALIAS) {
            s.ty = node.get("type").map(|t| self.tr(t));
            if k != TYPE_ALIAS {
                self.set_value(&mut s, node);
            }
        }
        self.out.push(s);
        Some(uid)
    }

    /// Adds the `extends` and `implements` relations of a declaration to its symbol.
    fn supertypes_of(&mut self, node: &'a Value, s: &mut Symbol) {
        for (key, rel) in [
            ("extendedTypes", "extends"),
            ("implementedTypes", "implements"),
        ] {
            for t in list(node, key) {
                let ty = self.tr(t);
                s.supertypes.push(Supertype {
                    relation: rel.into(),
                    ty,
                });
            }
        }
    }
}
