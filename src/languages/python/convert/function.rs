//! Builds the symbol of a function, method, constructor or property, with its modifiers and its
//! signature. A property carries its annotation as its type instead.

use super::Ctx;
use super::ext::put_labels;
use super::member_cx::MemberCx;
use super::name::Name;
use crate::languages::python::html::{Item, Object, Parameter};
use crate::model::{Kind, Symbol};

/// Adds the modifiers the labels name (async, classmethod, static, abstract), then sorts and
/// de-duplicates them.
fn add_modifiers(s: &mut Symbol, o: &Object) {
    for (label, modifier) in [
        ("async", "async"),
        ("classmethod", "classmethod"),
        ("staticmethod", "static"),
        ("abstractmethod", "abstract"),
    ] {
        if o.has_label(label) {
            s.modifiers.push(modifier.to_string());
        }
    }
    s.modifiers.sort();
    s.modifiers.dedup();
}

impl<'a> Ctx<'a> {
    /// Builds the symbol of one callable: its kind from its labels, its modifiers, its
    /// deprecation and, for a function, its signature. A property carries its annotation as its
    /// type instead.
    pub(super) fn function_symbol(
        &mut self,
        path: &str,
        node: &Object,
        parent: &str,
        scope: &str,
        public: bool,
        cx: MemberCx,
    ) -> Symbol {
        let in_class = matches!(cx, MemberCx::Class { .. });
        let name = Name(path).last();
        let is_property = node.has_label("property");
        let kind = if is_property {
            Kind::Property
        } else if in_class && name == "__init__" {
            Kind::Constructor
        } else if in_class {
            Kind::Method
        } else {
            Kind::Function
        };
        let mut s = Self::base_symbol(path, kind, node, parent, public);
        add_modifiers(&mut s, node);
        s.deprecated = node.deprecation();
        let (parameters, returns): (&[Parameter], Option<&str>) = match &node.item {
            Item::Function {
                parameters,
                returns,
            } => (parameters, returns.as_deref()),
            _ => (&[], None),
        };
        let returns = self.opt_type_ref(scope, returns);
        if is_property {
            s.ty = returns;
        } else {
            let drop_first = in_class && !s.modifiers.iter().any(|m| m == "static");
            s.signature = Some(self.signature(scope, parameters, drop_first, returns));
        }
        put_labels(&mut s, node);
        s
    }
}
