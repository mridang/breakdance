//! Reads one declaration page (a class, mixin, enum, extension or extension type) into an entry:
//! its docs, modifiers, type parameters, supertypes and the members its summary sections list.

use super::docs::{DocLines, raw_text};
use super::link::{Read, Seen, TypeText};
use super::member::MemberKind;
use super::model::{Entry, Kind, Sig, Supertypes, TypeParam};
use super::row::{Summary, next_dd};
use super::site::Ctx;
use crate::base::html::Node;
use std::iter::once;

/// A declaration's page: its main content, its kind, its name, the library it belongs to and the
/// directory of that library's page.
pub(crate) struct DeclPage<'a> {
    /// The main content the declaration is read from.
    main: Node<'a>,
    /// The kind of the declaration.
    kind: Kind,
    /// The name of the declaration.
    name: String,
    /// The library the declaration belongs to.
    library: String,
    /// The directory of the library page that documents the declaration.
    dir: String,
}

impl<'a> DeclPage<'a> {
    /// The type parameters the heading declares.
    const TYPE_PARAM: &'static str = "h1 .type-parameter";
    /// The description section of the page.
    const DESCRIPTION: &'static str = "section.desc";
    /// The paragraphs of the description.
    const PARAGRAPHS: &'static str = "p, pre";
    /// The modifier badges of the heading.
    const FEATURE: &'static str = "h1 a.feature";
    /// The term of a label row of the description: the supertypes and the keyword-named labels.
    const TERM: &'static str = "dt";
    /// The items of a supertype list.
    const ITEM: &'static str = "li";

    /// The page of a declaration of `kind` named `name` in `library`, under the directory `dir`.
    pub(crate) fn new(
        main: Node<'a>,
        kind: Kind,
        name: String,
        library: String,
        dir: String,
    ) -> Self {
        Self {
            main,
            kind,
            name,
            library,
            dir,
        }
    }

    /// The name of the declaration.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The library the declaration belongs to.
    pub(crate) fn library(&self) -> &str {
        &self.library
    }

    /// The directory of the library page that documents the declaration.
    pub(crate) fn dir(&self) -> &str {
        &self.dir
    }

    /// The declaration as an entry, with the type text its members and supertypes read.
    pub(crate) fn entry(&self, cx: &Ctx) -> (Entry, Seen) {
        let (supers, supers_seen) = self.inherit(cx);
        let (members, member_seen): (Vec<Entry>, Vec<Seen>) = self.members(cx).into_iter().unzip();
        let entry = Entry {
            docs: self.docs().map(|d| DocLines::new(&d).render()),
            labels: self.modifiers(),
            members,
            sig: Sig {
                type_params: TypeParam::read_in(&self.main, Self::TYPE_PARAM),
                supers,
                ..Sig::of(self.kind)
            },
            ..self.kind.entry(&self.name)
        };
        (entry, Seen::all(member_seen).join(supers_seen))
    }

    /// The main content the declaration is read from.
    fn node(&self) -> Node<'a> {
        self.main
    }

    /// The text of the description paragraphs, one per paragraph, when there are any.
    fn docs(&self) -> Option<String> {
        let docs: Vec<String> = self
            .node()
            .all(Self::DESCRIPTION)
            .iter()
            .flat_map(|d| d.all(Self::PARAGRAPHS).into_iter().map(raw_text))
            .map(|p| p.trim().to_string())
            .collect();
        (!docs.is_empty()).then(|| docs.join("\n\n"))
    }

    /// The modifier badges of the heading, named as the entry reads them.
    fn modifiers(&self) -> Vec<String> {
        self.node()
            .all(Self::FEATURE)
            .into_iter()
            .filter_map(|f| match f.text().as_str() {
                "abstract" | "interface" | "base" | "final" | "sealed" => Some(f.text()),
                "mixin" => Some("mixinClass".to_string()),
                _ => None,
            })
            .collect()
    }

    /// The members of every summary section of the declaration, in row order, each with what its
    /// reading found.
    fn members(&self, cx: &Ctx) -> Vec<Read> {
        let is_enum = self.kind == Kind::Enum;
        Summary::all(self.node())
            .into_iter()
            .filter_map(|s| s.id().map(|sec| (sec, s.rows())))
            .flat_map(|(sec, rows)| {
                rows.into_iter()
                    .filter_map(|row| row.member(sec, self.name(), cx))
                    .flat_map(|(m, e, seen)| place(m, e, seen, is_enum, self.name()))
                    .collect::<Vec<Read>>()
            })
            .collect()
    }

    /// The supertypes of the declaration: `implements`, `mixins` and `on`, and `extends`. The
    /// `Inheritance` chain runs from `Object` down to the type, so the entry before the last one is
    /// the superclass.
    fn inherit(&self, cx: &Ctx) -> (Supertypes, Seen) {
        self.node()
            .all(Self::TERM)
            .into_iter()
            .filter(|dt| dt.attr("id").is_none())
            .filter_map(|dt| next_dd(dt).map(|dd| (dt.text(), dd)))
            .fold(
                (Supertypes::default(), Seen::default()),
                |(supers, seen), (label, dd)| match label.as_str() {
                    "Implemented types" => {
                        let (items, found) = list(dd, cx);
                        let implements = supers.implements.into_iter().chain(items).collect();
                        (
                            Supertypes {
                                implements,
                                ..supers
                            },
                            seen.join(found),
                        )
                    }
                    "Mixed in types" => {
                        let (items, found) = list(dd, cx);
                        let mixins = supers.mixins.into_iter().chain(items).collect();
                        (Supertypes { mixins, ..supers }, seen.join(found))
                    }
                    "Superclass constraints" => {
                        let (items, found) = list(dd, cx);
                        let on = supers.on.into_iter().chain(items).collect();
                        (Supertypes { on, ..supers }, seen.join(found))
                    }
                    "Inheritance" => {
                        let (items, found) = list(dd, cx);
                        let extends = match items.len() {
                            n if n >= 3 && supers.extends.is_none() => Some(items[n - 2].clone()),
                            _ => supers.extends.clone(),
                        };
                        (Supertypes { extends, ..supers }, seen.join(found))
                    }
                    _ => (supers, seen),
                },
            )
    }
}

/// The entries a member row yields in a declaration: a getter and setter row also yields its
/// setter, ahead of the getter. An enum's constant that is typed by the enum is an enum constant.
fn place(m: MemberKind, e: Entry, seen: Seen, is_enum: bool, owner: &str) -> Vec<Read> {
    let enum_value = is_enum && m == MemberKind::Constant && e.sig.ty.as_deref() == Some(owner);
    let setter = (m == MemberKind::Pair).then(|| (MemberKind::pair_setter(&e), Seen::default()));
    let kind = m.declaration_kind(enum_value);
    let entry = if kind == Kind::EnumConstant {
        MemberKind::enum_constant(&e)
    } else {
        e.map_sig(|s| Sig { kind, ..s })
    };
    setter.into_iter().chain(once((entry, seen))).collect()
}

/// The types a description list names, one per item, with what their links say.
fn list(dd: Node<'_>, cx: &Ctx) -> (Vec<String>, Seen) {
    let (items, found): (Vec<String>, Vec<Seen>) = dd
        .all(DeclPage::ITEM)
        .into_iter()
        .map(|l| TypeText::new(l).read(cx))
        .unzip();
    (items, Seen::all(found))
}
