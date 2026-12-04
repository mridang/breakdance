//! One `impl` block on a type's page: its header, its members, and the trait it implements.

use super::assoc::AssocItem;
use super::generic::Generic;
use super::impl_header::ImplHeader;
use super::impl_scope::ImplScope;
use super::node::{Node, Skip};
use super::reading::Found;
use super::scope::Scope;
use super::text::Text;
use super::trait_impl::TraitImpl;
use crate::model::Supertype;

/// A `section.impl` element.
#[derive(Clone, Copy)]
pub(crate) struct ImplBlock<'a>(pub(crate) Node<'a>);

impl<'a> ImplBlock<'a> {
    const HEADING: &'static str = "h3.code-header";
    /// The members of an impl whose members sit in the `details` that wraps the block.
    const DETAILS_MEMBERS: &'static str = ".impl-items section.method, \
        .impl-items section.associatedtype, .impl-items section.associatedconstant";
    /// The members of an impl whose `.impl-items` block follows the block.
    const MEMBERS: &'static str =
        "section.method, section.associatedtype, section.associatedconstant";

    fn heading(&self) -> Option<Node<'a>> {
        self.0.first(Self::HEADING)
    }

    /// The header as written, without its where-clause; none when the block has no heading.
    pub(crate) fn header(&self) -> Option<String> {
        self.heading().map(|h| h.text(Skip::Where))
    }

    /// The member sections of the block. rustdoc wraps each impl in a `details` whose
    /// `.impl-items` block holds the members, so they are not descendants of the block itself.
    pub(crate) fn members(&self) -> Vec<Node<'a>> {
        match self.0.ancestors().find(|a| a.tag() == "details") {
            Some(d) => d.select(Self::DETAILS_MEMBERS),
            None => self
                .0
                .following()
                .find(|a| a.has("impl-items"))
                .map(|items| items.select(Self::MEMBERS))
                .unwrap_or_default(),
        }
    }

    /// The members of an inherent impl, read as members of the type at `path`.
    pub(crate) fn inherent(&self, sc: &Scope<'_>, path: &str, found: &mut Found) {
        let Some(h3) = self.heading() else {
            return;
        };
        let hdr = ImplHeader::parse(&h3.text(Skip::Where));
        let isc = sc.with(&Generic::names(&Generic::list(&hdr.generics)));
        let scope = ImplScope {
            ty: hdr.rest,
            generics: hdr.generics,
            wheres: h3.where_clause(),
        };
        for m in self.members() {
            AssocItem(m).read(&isc, path, Some(&scope), false, found);
        }
    }

    /// Records the trait this block implements as a supertype, and its entry in `list`.
    pub(crate) fn trait_impl(
        &self,
        sc: &Scope<'_>,
        supertypes: &mut Vec<Supertype>,
        list: &mut Vec<TraitImpl>,
    ) {
        let Some(h3) = self.heading() else {
            return;
        };
        let hdr = ImplHeader::parse(&h3.text(Skip::Where));
        let negative = hdr.rest.starts_with('!');
        let rest = hdr.rest.trim_start_matches('!').trim_start();
        let Some(i) = Text(rest).find_top(" for ") else {
            return;
        };
        let trait_text = rest[..i].trim().to_string();
        let isc = sc.with(&Generic::names(&Generic::list(&hdr.generics)));
        supertypes.push(Supertype {
            relation: if negative {
                "not_implements"
            } else {
                "implements"
            }
            .into(),
            ty: isc.type_ref(&trait_text),
        });
        let items = self
            .members()
            .into_iter()
            .map(|m| {
                m.attr("id")
                    .split_once('.')
                    .map_or(String::new(), |x| x.1.to_string())
            })
            .collect();
        list.push(TraitImpl {
            trait_text,
            generics: hdr.generics,
            wheres: h3.where_clause(),
            items,
        });
    }
}
