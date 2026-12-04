//! Builds the symbol of an attribute, with its annotation, value and kind.

use super::Ctx;
use super::deprecation::deprecation;
use super::ext::put_labels;
use super::helpers::{last_seg, underscore_private};
use super::symbol::{MemberCx, base_symbol, has_label};
use crate::model::{Kind, Symbol};
use crate::python::html::{Item, Object};

impl<'a> Ctx<'a> {
    pub(super) fn attribute_symbol(
        &mut self,
        path: &str,
        node: &Object,
        parent: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
    ) -> Symbol {
        let (annotation, value) = match &node.item {
            Item::Attribute { annotation, value } => (annotation.as_deref(), value.as_deref()),
            _ => (None, None),
        };
        let name = last_seg(path);
        let in_class = matches!(cx, MemberCx::Class { .. });
        let enum_class = matches!(cx, MemberCx::Class { enum_class: true });
        let mut ty = self.opt_type_ref(scope, annotation);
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
        } else if enum_class && !underscore_private(name) && has_label(node, "class-attribute") {
            Kind::EnumCase
        } else if modifiers.iter().any(|m| m == "final") || upper {
            Kind::Constant
        } else if in_class {
            Kind::Field
        } else {
            Kind::Variable
        };
        let mut s = base_symbol(path, kind, node, parent, public);
        if type_alias {
            ty = self.opt_type_ref(scope, value);
        } else if let Some(v) = value {
            s.value = Some(v.to_string());
        }
        s.ty = ty;
        s.modifiers = modifiers;
        s.deprecated = deprecation(node.docs.as_deref());
        put_labels(&mut s, node);
        s
    }
}
