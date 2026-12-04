//! A `section.tsd-member`: one member of a class, interface or enum page, with its signatures.

use super::accessor_pair::AccessorPair;
use super::element::Element;
use super::labels::Labels;
use super::object::Object;
use super::page_header::PageHeader;
use super::signature_slot::SignatureSlot;
use super::ts_sig::TsSig;
use crate::base::html::Entry;
use crate::model::Visibility;

/// One member section: its heading, its signature list and its visibility tags.
pub(crate) struct MemberSection<'a>(Element<'a>);

impl<'a> MemberSection<'a> {
    const HEADING: &'static str = "h3";

    pub(crate) fn new(section: Element<'a>) -> Self {
        Self(section)
    }

    /// Every signature of the member: one per list item, else the section's own signature.
    fn slots(&self) -> Vec<SignatureSlot<'a>> {
        match self.0.child("ul", Some("tsd-signatures")) {
            Some(ul) => ul
                .children_named("li")
                .into_iter()
                .filter_map(|li| {
                    li.child("div", Some("tsd-signature"))
                        .map(|sig| SignatureSlot::new(li, sig))
                })
                .collect(),
            None => self
                .0
                .child("div", Some("tsd-signature"))
                .map(|sig| SignatureSlot::new(self.0, sig))
                .into_iter()
                .collect(),
        }
    }

    /// Private or protected when the section or its labels say so, public otherwise.
    fn visibility(&self, labels: &Labels) -> Visibility {
        if self.0.has_class("tsd-is-private") || labels.has("Private") {
            Visibility::Private
        } else if self.0.has_class("tsd-is-protected") || labels.has("Protected") {
            Visibility::Protected
        } else {
            Visibility::Public
        }
    }

    /// The entries of this member: one per signature, then the merged accessor. `instance` is
    /// whether the owning page is a class or interface, whose members are named with `#`.
    pub(crate) fn entries(&self, owner: &PageHeader, instance: bool) -> Vec<Entry<TsSig>> {
        let Some(heading) = self.0.one(Self::HEADING) else {
            return vec![];
        };
        let name = heading
            .child("span", None)
            .map(|e| e.text())
            .unwrap_or_default();
        if name.is_empty() {
            return vec![Object::note(&owner.id, "member without a name")];
        }
        let labels = Labels::of(heading);
        let sep = if instance && !labels.has("Static") {
            '#'
        } else {
            '.'
        };
        let base = format!("{}{sep}{name}", owner.id);
        let (visibility, modifiers) = (self.visibility(&labels), labels.modifiers());
        let mut out = vec![];
        let mut getset = vec![];
        for slot in self.slots() {
            let read = slot.read();
            if read.is_accessor() {
                getset.push(read);
                continue;
            }
            let kind = read.member_kind();
            let (path, vis, mods) = if kind == "enum_case" {
                (format!("{}.{name}", owner.id), Visibility::Public, vec![])
            } else {
                (base.clone(), visibility, modifiers.clone())
            };
            let mut e = Object::signature(kind, &name, path, read);
            e.sig.place(Some(owner.id.clone()), vis, mods);
            out.push(e);
        }
        if !getset.is_empty() {
            let pair = AccessorPair::new(getset);
            out.extend(pair.property(&name, base, Some(owner.id.clone()), (visibility, modifiers)));
        }
        out
    }
}
