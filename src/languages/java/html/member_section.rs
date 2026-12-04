//! A `section.detail`: one declared member of a class page, and the kind of member its section
//! names.

use super::constants::Constants;
use super::doc_section::DocSection;
use super::member_signature::MemberSignature;
use super::node::Node;
use super::owner::Owner;
use crate::languages::java::dump::{JMember, MemberKind};

/// One member's detail section.
#[derive(Clone, Copy)]
pub(crate) struct MemberSection<'a>(Node<'a>);

impl<'a> MemberSection<'a> {
    const SIGNATURE: &'static str = "div.member-signature";

    pub(crate) fn new(node: Node<'a>) -> Self {
        Self(node)
    }

    /// The kind of member, from the nearest section the detail sits in. None when that section is
    /// not one of the member sections.
    pub(crate) fn kind(self) -> Option<MemberKind> {
        let mut cur = self.0.element().parent();
        while let Some(n) = cur {
            if let Some(e) = scraper::ElementRef::wrap(n) {
                if e.value().name() == "section" {
                    let node = Node::new(e);
                    return if node.has_class("constructor-details") {
                        Some(MemberKind::Constructor)
                    } else if node.has_class("method-details") || node.has_class("member-details") {
                        Some(MemberKind::Method)
                    } else if node.has_class("field-details") {
                        Some(MemberKind::Field)
                    } else if node.has_class("constant-details") {
                        Some(MemberKind::EnumConstant)
                    } else {
                        None
                    };
                }
            }
            cur = n.parent();
        }
        None
    }

    /// The member of the given kind, read from the section, or none when it has no signature.
    /// The owner decides the implicit modifiers, and the constants page the value of a field.
    pub(crate) fn read(
        self,
        kind: MemberKind,
        owner: Owner<'_>,
        consts: &Constants,
    ) -> Option<JMember> {
        let sig = MemberSignature::new(self.0.first(Self::SIGNATURE)?);
        let name = sig.name();
        let modifiers = sig
            .modifiers()
            .with_member_implicit(kind, owner.kind.is_interface());
        let annotations = sig.annotations();
        let type_parameters = sig.type_parameters();
        let ret = sig.return_type();
        let (parameters, var_args) = sig.parameters();
        let throws = sig.exceptions();
        let docs = DocSection::new(self.0).docs();
        let constant_value = if kind == MemberKind::Field {
            consts
                .get(&format!("{}.{name}", owner.qualified_name))
                .map(|c| c.literal())
        } else {
            None
        };
        let doc = docs.comment();
        let (name, return_type, ty) = match kind {
            MemberKind::Constructor => ("<init>".to_string(), Some("void".to_string()), None),
            MemberKind::Method => (name, ret, None),
            _ => (name, None, ret),
        };
        Some(JMember {
            kind,
            name,
            modifiers: modifiers.into_sorted(),
            annotations,
            deprecated: docs.deprecated,
            doc,
            type_parameters,
            return_type,
            var_args,
            default_value: docs.default,
            parameters,
            throws,
            ty,
            constant_value,
        })
    }
}
