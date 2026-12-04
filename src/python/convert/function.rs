//! Builds the symbol of a function, method, constructor or property, with its modifiers and its
//! signature: each parameter with its kind, annotation and default, and the return type.

use super::Ctx;
use super::deprecation::deprecation;
use super::ext::put_labels;
use super::helpers::last_seg;
use super::symbol::{MemberCx, base_symbol, has_label};
use crate::model::{Kind, Param, ParamKind, Signature, Symbol, TypeRef};
use crate::python::html::{ArgKind, Item, Object, Parameter};

/// Adds the modifiers the labels name (async, classmethod, static, abstract), then sorts and
/// de-duplicates them.
pub(super) fn add_modifiers(s: &mut Symbol, o: &Object) {
    for (label, modifier) in [
        ("async", "async"),
        ("classmethod", "classmethod"),
        ("staticmethod", "static"),
        ("abstractmethod", "abstract"),
    ] {
        if has_label(o, label) {
            s.modifiers.push(modifier.to_string());
        }
    }
    s.modifiers.sort();
    s.modifiers.dedup();
}

fn param_kind(kind: ArgKind) -> ParamKind {
    match kind {
        ArgKind::PositionalOrKeyword => ParamKind::Positional,
        ArgKind::PositionalOnly => ParamKind::PositionalOnly,
        ArgKind::KeywordOnly => ParamKind::KeywordOnly,
        ArgKind::VariadicPositional => ParamKind::Variadic,
        ArgKind::VariadicKeyword => ParamKind::KeywordVariadic,
    }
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
        let name = last_seg(path);
        let is_property = has_label(node, "property");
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
        add_modifiers(&mut s, node);
        s.deprecated = deprecation(node.docs.as_deref());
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

    /// The signature of a callable. The first parameter is dropped when it is the receiver of an
    /// instance method.
    fn signature(
        &self,
        scope: &str,
        parameters: &[Parameter],
        drop_first: bool,
        returns: Option<TypeRef>,
    ) -> Signature {
        let params = parameters
            .iter()
            .skip(usize::from(drop_first))
            .map(|p| {
                let kind = param_kind(p.kind);
                let default = p.default.clone();
                let optional = default.is_some()
                    || matches!(kind, ParamKind::Variadic | ParamKind::KeywordVariadic);
                Param {
                    name: p.name.clone(),
                    kind,
                    ty: self.opt_type_ref(scope, p.annotation.as_deref()),
                    optional,
                    default,
                }
            })
            .collect();
        Signature {
            params,
            returns,
            throws: vec![],
        }
    }
}
