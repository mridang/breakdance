//! One class page of `javadoc -d`: its heading, signature, docs and members.

use super::class_heading::ClassHeading;
use super::constants::Constants;
use super::doc_section::DocSection;
use super::heritage::Heritage;
use super::member_section::MemberSection;
use super::node::Node;
use super::owner::Owner;
use super::type_params::TypeParams;
use super::type_signature::TypeSignature;
use crate::base::html::collapse_whitespace;
use crate::languages::java::dump::{JMember, JType, Nesting, TypeKind};

/// A class, interface, enum, record or annotation page. The root is the page's document.
#[derive(Clone, Copy)]
pub(crate) struct ClassPage<'a>(Node<'a>);

impl<'a> ClassPage<'a> {
    const SIGNATURE: &'static str = "div.type-signature";
    const DESCRIPTION: &'static str = "section.class-description";
    const ENCLOSING: &'static str = "dl.notes dt";
    const DETAIL: &'static str = "section.detail";

    pub(crate) fn new(root: Node<'a>) -> Self {
        Self(root)
    }

    /// The type the page declares, with its members, or None when the page is not a class page.
    pub(crate) fn read(self, consts: &Constants) -> Option<JType> {
        let sig = TypeSignature::new(self.0.first(Self::SIGNATURE)?);
        let heading = ClassHeading::read(self.0)?;
        let kind = heading.kind;
        let nesting = self.nesting();
        let qn = heading.qualified_name();
        let name_el = sig.name()?;
        let scope = self.0.first(Self::DESCRIPTION).unwrap_or(self.0);
        let docs = DocSection::new(scope).docs();
        let members = self.members(sig, name_el, kind, &qn, consts);
        let name_text = collapse_whitespace(&name_el.qualified_text());
        let heritage = Heritage::read(&sig.heritage_text(), kind, &qn);
        Some(JType {
            kind,
            nesting,
            modifiers: sig.modifiers(kind, nesting),
            annotations: sig.annotations(),
            deprecated: docs.deprecated,
            doc: docs.comment(),
            type_parameters: TypeParams::of_name(&name_text).into_vec(),
            superclass: heritage.superclass,
            interfaces: heritage.interfaces,
            permits: heritage.permits,
            members,
            qualified_name: qn,
        })
    }

    /// The record components, then every member detail in document order.
    fn members(
        self,
        sig: TypeSignature<'a>,
        name_el: Node<'a>,
        kind: TypeKind,
        qn: &str,
        consts: &Constants,
    ) -> Vec<JMember> {
        let mut members: Vec<JMember> = Vec::new();
        if kind == TypeKind::Record {
            members.extend(sig.components(name_el));
        }
        let owner = Owner {
            kind,
            qualified_name: qn,
        };
        for detail in self.0.all(Self::DETAIL) {
            let section = MemberSection::new(detail);
            let Some(member_kind) = section.kind() else {
                continue;
            };
            if let Some(m) = section.read(member_kind, owner, consts) {
                members.push(m);
            }
        }
        members
    }

    /// A type is nested when its notes name an enclosing type.
    fn nesting(self) -> Nesting {
        let scope = self.0.first(Self::DESCRIPTION).unwrap_or(self.0);
        let notes = scope.all(Self::ENCLOSING);
        match notes.iter().any(|dt| dt.text().starts_with("Enclosing")) {
            true => Nesting::Member,
            false => Nesting::TopLevel,
        }
    }
}
