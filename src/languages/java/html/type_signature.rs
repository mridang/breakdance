//! The `div.type-signature` of a class page: the name, modifiers, annotations, supertypes and, for
//! a record, the components.

use super::annotations::Annotations;
use super::modifier_list::ModifierList;
use super::node::Node;
use super::param_list::ParamList;
use crate::base::html::collapse_whitespace;
use crate::languages::java::dump::{JMember, MemberKind, Modifier, Nesting, TypeKind};

/// The signature block of a type.
#[derive(Clone, Copy)]
pub(crate) struct TypeSignature<'a>(Node<'a>);

impl<'a> TypeSignature<'a> {
    const NAME: &'static str = "span.element-name";
    const MODIFIERS: &'static str = "span.modifiers";
    const ANNOTATIONS: &'static str = "span.annotations";
    const HERITAGE: &'static str = "span.extends-implements";

    pub(crate) fn new(node: Node<'a>) -> Self {
        Self(node)
    }

    /// The node of the type's name, which the type parameters and components are read from.
    pub(crate) fn name(self) -> Option<Node<'a>> {
        self.0.first(Self::NAME)
    }

    /// The modifiers the signature prints, without the keyword of the type's kind, and the implicit
    /// ones javadoc leaves out, in printed order.
    pub(crate) fn modifiers(self, kind: TypeKind, nesting: Nesting) -> Vec<Modifier> {
        self.0
            .first(Self::MODIFIERS)
            .map(|m| ModifierList::parse_type(&m.text()))
            .unwrap_or_default()
            .with_type_implicit(kind, nesting == Nesting::Member)
            .into_sorted()
    }

    /// The annotations the signature prints.
    pub(crate) fn annotations(self) -> Vec<String> {
        self.0
            .first(Self::ANNOTATIONS)
            .map(|a| Annotations::take(collapse_whitespace(&a.qualified_text()).trim()).0)
            .unwrap_or_default()
    }

    /// The `extends`, `implements` and `permits` text the signature prints.
    pub(crate) fn heritage_text(self) -> String {
        self.0
            .first(Self::HERITAGE)
            .map(|e| collapse_whitespace(&e.qualified_text()))
            .unwrap_or_default()
    }

    /// The record components: the parenthesised list after the name in the signature.
    pub(crate) fn components(self, name: Node<'a>) -> Vec<JMember> {
        let whole = collapse_whitespace(&self.0.qualified_text());
        let name = collapse_whitespace(&name.qualified_text());
        let Some(at) = whole.find(&name) else {
            return Vec::new();
        };
        let rest = whole[at + name.len()..].trim_start();
        let Some(inner) = balanced(rest) else {
            return Vec::new();
        };
        ParamList::parse(inner)
            .params
            .into_iter()
            .map(|p| JMember {
                kind: MemberKind::RecordComponent,
                name: p.name,
                modifiers: vec![Modifier::Public],
                ty: Some(p.ty),
                ..Default::default()
            })
            .collect()
    }
}

/// The text between a `(` and its matching `)`, for a string that starts with `(`.
fn balanced(s: &str) -> Option<&str> {
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&s[1..i]);
                }
            }
            _ => {}
        }
    }
    None
}
