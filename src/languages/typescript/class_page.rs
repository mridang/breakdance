//! The class, interface and enum page reader: a class's entry with its supertypes and members, an
//! interface's call signatures, and each member section's signatures, accessors and index
//! signatures.

use super::declaration::{Declaration, SignatureSlot, direct_child, direct_children};
use super::model::{
    Labels, PageHeader, PageKind, SignatureEntry, TsSig, named, place, signature_entry, unresolved,
};
use super::signature::SigText;
use crate::base::html::{Entry, Node, collapse_whitespace};
use crate::model::Visibility;
use scraper::ElementRef;
use std::iter::once;

/// The heading that names a member section, with its label tags.
const HEADING: &str = "h3";
/// The name of a member inside its heading.
const NAME: &str = "span";
/// The list of a member's signatures, one item per signature.
const SIGNATURE_LIST: &str = "ul.tsd-signatures";
/// One item of a signature list.
const ITEM: &str = "li";
/// The block that prints one signature.
const SIGNATURE: &str = "div.tsd-signature";

/// The entries of a class or interface page: its own entry, with its supertypes and members, and
/// for an interface its call signatures.
pub(crate) fn class(root: Node, p: &PageHeader) -> Vec<Entry<TsSig>> {
    let interface = p.kind == PageKind::Interface;
    let decl = Declaration(root);
    let page = decl.page_entry(p, if interface { "interface" } else { "class" });
    let placed = if p.is_abstract {
        page.sig
            .placed(p.parent(), Visibility::Public, vec!["abstract".into()])
    } else {
        page.sig
    };
    let calls = if interface {
        call_signatures(root, p)
    } else {
        vec![]
    };
    let members = members(root, p).into_iter().chain(calls).collect();
    let sig = TsSig {
        sig: SigText {
            tparams: p.generics.clone(),
            ..placed.sig
        },
        supertypes: decl.supertypes(&p.name),
        ..placed
    };
    vec![Entry {
        sig,
        members,
        ..page
    }]
}

/// The entry of an enum page: its own entry, with its members.
pub(crate) fn enumeration(root: Node, p: &PageHeader) -> Vec<Entry<TsSig>> {
    let page = Declaration(root).page_entry(p, "enum");
    let members = members(root, p);
    vec![Entry { members, ..page }]
}

/// The member sections of the page in page order, then the index signatures of the page. A class
/// and an interface name their members with `#`, an enum with `.`.
fn members(root: Node, p: &PageHeader) -> Vec<Entry<TsSig>> {
    let instance = matches!(p.kind, PageKind::Class | PageKind::Interface);
    let decl = Declaration(root);
    decl.members()
        .into_iter()
        .map(MemberSection)
        .flat_map(|m| m.entries(p, instance))
        .chain(
            decl.index_signatures()
                .into_iter()
                .filter_map(|item| index_signature(item, p)),
        )
        .collect()
}

/// One `section.tsd-member`: one member of a class, interface or enum page, with its signatures.
struct MemberSection<'a>(Node<'a>);

impl<'a> MemberSection<'a> {
    /// Every signature of the member: one per list item, else the section's own signature.
    fn slots(&self) -> Vec<SignatureSlot<'a>> {
        match direct_child(self.0, SIGNATURE_LIST) {
            Some(ul) => direct_children(ul, ITEM)
                .into_iter()
                .filter_map(|li| direct_child(li, SIGNATURE).map(|sig| SignatureSlot::new(li, sig)))
                .collect(),
            None => direct_child(self.0, SIGNATURE)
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
    fn entries(&self, owner: &PageHeader, instance: bool) -> Vec<Entry<TsSig>> {
        let Some(heading) = self.0.first(HEADING) else {
            return vec![];
        };
        let name = direct_child(heading, NAME)
            .map(|e| e.text())
            .unwrap_or_default();
        if name.is_empty() {
            return vec![unresolved(&owner.id, "member without a name")];
        }
        let labels = Labels::of(heading);
        let sep = if instance && !labels.has("Static") {
            '#'
        } else {
            '.'
        };
        let base = format!("{}{sep}{name}", owner.id);
        let visibility = self.visibility(&labels);
        let modifiers = labels.modifiers();
        let reads: Vec<SignatureEntry> = self.slots().iter().map(|s| s.read()).collect();
        let (accessors, plain): (Vec<SignatureEntry>, Vec<SignatureEntry>) =
            reads.into_iter().partition(|r| r.is_accessor());
        let pair = AccessorPair(accessors).property(
            &name,
            base.clone(),
            Some(owner.id.clone()),
            (visibility, modifiers.clone()),
        );
        plain
            .into_iter()
            .map(|read| {
                let kind = read.member_kind();
                let (path, vis, mods) = if kind == "enum_case" {
                    (format!("{}.{name}", owner.id), Visibility::Public, vec![])
                } else {
                    (base.clone(), visibility, modifiers.clone())
                };
                place(
                    signature_entry(kind, &name, path, read),
                    Some(owner.id.clone()),
                    vis,
                    mods,
                )
            })
            .chain(pair)
            .collect()
    }
}

/// The `get` and `set` signatures of one member.
struct AccessorPair(Vec<SignatureEntry>);

impl AccessorPair {
    /// The index of the first signature of the given `tsd-kind-*` class.
    fn position(&self, kind: &str) -> Option<usize> {
        self.0.iter().position(|s| s.kind.as_deref() == Some(kind))
    }

    /// One property for the member's `get` and `set` signatures. Its type is the getter's return
    /// type, or the setter's parameter type; without a setter it is readonly. Its doc comment,
    /// location and notes come from the getter, else the setter.
    fn property(
        self,
        name: &str,
        base: String,
        parent: Option<String>,
        (visibility, modifiers): (Visibility, Vec<String>),
    ) -> Option<Entry<TsSig>> {
        let get = self.position(SignatureSlot::GET);
        let set = self.position(SignatureSlot::SET);
        let ty = get
            .and_then(|i| self.0[i].sig.ty.clone())
            .or_else(|| set.and_then(|i| self.0[i].sig.params.as_ref()?.first()?.ty.clone()));
        let accessor = match (get.is_some(), set.is_some()) {
            (true, true) => "get/set",
            (true, false) => "get",
            _ => "set",
        };
        let modifiers = if set.is_none() && !modifiers.iter().any(|m| m == "readonly") {
            modifiers
                .into_iter()
                .chain(once("readonly".to_string()))
                .collect()
        } else {
            modifiers
        };
        let src = self.0.into_iter().nth(get.or(set)?)?;
        let src = SignatureEntry {
            sig: SigText {
                ty,
                ..Default::default()
            },
            ..src
        };
        let entry = signature_entry("property", name, base, src);
        Some(Entry {
            sig: TsSig {
                accessor: Some(accessor),
                ..entry.sig.placed(parent, visibility, modifiers)
            },
            ..entry
        })
    }
}

/// The call signatures of an interface, read from its declaration signature: the lines of its
/// header block that start with `(` or `<`, and parse to a parameter list.
fn call_signatures(root: Node, p: &PageHeader) -> Vec<Entry<TsSig>> {
    let Some(header) = Declaration(root).signature() else {
        return vec![];
    };
    header_lines(header)
        .into_iter()
        .filter_map(|line| {
            let line = line.trim().trim_end_matches(';').trim();
            if !(line.starts_with('(') || line.starts_with('<')) {
                return None;
            }
            let sig = SigText::parse(&format!("call{line}"));
            sig.params.is_some().then(|| {
                named(
                    "call_signature",
                    "()",
                    format!("{}#()", p.id),
                    vec![],
                    TsSig {
                        sig,
                        parent: Some(p.id.clone()),
                        visibility: Some(Visibility::Public),
                        ..Default::default()
                    },
                )
            })
        })
        .collect()
}

/// The lines of a header block: its text split at `<br>` elements, whitespace collapsed.
fn header_lines(header: Node) -> Vec<String> {
    header
        .0
        .children()
        .fold(vec![String::new()], |lines, child| {
            match (child.value().as_text(), ElementRef::wrap(child)) {
                (Some(t), _) => append_text(lines, t),
                (None, Some(c)) if c.value().name() == "br" => {
                    lines.into_iter().chain(once(String::new())).collect()
                }
                (None, Some(c)) => append_text(lines, &c.text().collect::<String>()),
                (None, None) => lines,
            }
        })
        .iter()
        .map(|l| collapse_whitespace(l))
        .collect()
}

/// The lines with `piece` appended to the last one.
fn append_text(lines: Vec<String>, piece: &str) -> Vec<String> {
    let last = lines.len().saturating_sub(1);
    lines
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            if i == last {
                format!("{line}{piece}")
            } else {
                line
            }
        })
        .collect()
}

/// An index signature such as `[key: string]: T` that the page lists, or a note when it has no
/// key. Nothing when it has no signature text.
fn index_signature(item: Node, p: &PageHeader) -> Option<Entry<TsSig>> {
    let sig_el = direct_child(item, SIGNATURE)?;
    let sig = SigText::parse(&sig_el.text());
    let Some(key) = sig.index_key.clone() else {
        return Some(unresolved(&p.id, "index signature without a key"));
    };
    let key_type = key
        .split_once(':')
        .map(|(_, t)| t.trim().replace(' ', ""))
        .unwrap_or_else(|| "any".into());
    let path = format!("{}#[{key_type}]", p.id);
    Some(named(
        "index_signature",
        &format!("[{key}]"),
        path,
        vec![],
        TsSig {
            sig,
            parent: Some(p.id.clone()),
            ..Default::default()
        },
    ))
}
