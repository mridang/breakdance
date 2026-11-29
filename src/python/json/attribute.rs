//! Builds the symbol of an attribute, with its annotation, value and kind.

use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn attribute_symbol(
        &mut self,
        path: &str,
        node: &Value,
        parent: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
    ) -> Symbol {
        let name = last_seg(path);
        let lbl = labels(node);
        let in_class = matches!(cx, MemberCx::Class { .. });
        let enum_class = matches!(cx, MemberCx::Class { enum_class: true });
        let annotation = node.get("annotation").cloned().unwrap_or(Value::Null);
        let mut ty = self.type_ref(scope, &annotation);
        let mut modifiers = Vec::new();
        let mut type_alias = false;
        if let Some(t) = &ty {
            let head = last_seg(t.text.split('[').next().unwrap_or(""));
            match head {
                "ClassVar" | "Final" | "ReadOnly" => {
                    modifiers.push(
                        match head {
                            "ClassVar" => "classvar",
                            "Final" => "final",
                            _ => "readonly",
                        }
                        .to_string(),
                    );
                    ty = if t.args.len() == 1 {
                        Some(t.args[0].clone())
                    } else {
                        None
                    };
                }
                "TypeAlias" => type_alias = true,
                _ => {}
            }
        }
        let upper = name.chars().any(|c| c.is_ascii_uppercase())
            && name
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        let kind = if type_alias {
            Kind::TypeAlias
        } else if enum_class && !underscore_private(name) && lbl.contains(&"class-attribute") {
            Kind::EnumCase
        } else if modifiers.iter().any(|m| m == "final") || upper {
            Kind::Constant
        } else if in_class {
            Kind::Field
        } else {
            Kind::Variable
        };
        let mut s = base_symbol(path, kind, node, parent, public);
        let value = node.get("value").cloned().unwrap_or(Value::Null);
        if type_alias {
            ty = self.type_ref(scope, &value);
        } else if !value.is_null() {
            s.value = Some(self.text(&value));
        }
        s.ty = ty;
        s.modifiers = modifiers;
        let decs = self.decorators(node);
        s.deprecated = self.deprecation(&decs, s.docs.as_deref());
        put_labels(&mut s, node);
        s
    }
}
