//! The TypeDoc page model: what a title announces, the header of a page, the labels and doc
//! comments printed with a declaration, relation notes and supertypes, and the TypeScript data that
//! every object entry carries. The entry constructors that build those objects live here too.

use super::declaration::direct_children;
use super::signature::SigText;
use crate::base::html::{Entry, Node, collapse_whitespace};
use crate::model::{Deprecation, Location, Visibility};
use scraper::ElementRef;
use std::iter::once;

/// The text of an element without the text of the children named in `skip`, whitespace collapsed.
/// Text directly inside the element counts, and so does the text of any other child element.
/// `Node::own_text` leaves child elements out entirely, which a title and a list item both need
/// the other way round.
fn text_outside(node: Node<'_>, skip: &[&str]) -> String {
    let out: String = node
        .0
        .children()
        .map(|child| match child.value().as_text() {
            Some(t) => t.to_string(),
            None => match ElementRef::wrap(child) {
                Some(c) if !skip.contains(&c.value().name()) => c.text().collect::<String>(),
                _ => String::new(),
            },
        })
        .collect();
    collapse_whitespace(&out)
}

/// Whether any class of the element starts with `prefix`. `Node::has_class` needs a whole class
/// name, and TypeDoc's tag classes are matched by their prefix.
fn has_class_prefix(node: Node<'_>, prefix: &str) -> bool {
    node.0.value().classes().any(|c| c.starts_with(prefix))
}

/// The declaration kinds a page title can announce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PageKind {
    Class,
    Interface,
    Enum,
    Function,
    Variable,
    TypeAlias,
    Namespace,
    Module,
}

impl PageKind {
    /// The words each kind's title starts with.
    const WORDS: &'static [(&'static str, PageKind)] = &[
        ("Type Alias ", PageKind::TypeAlias),
        ("Class ", PageKind::Class),
        ("Interface ", PageKind::Interface),
        ("Enumeration ", PageKind::Enum),
        ("Function ", PageKind::Function),
        ("Variable ", PageKind::Variable),
        ("Namespace ", PageKind::Namespace),
        ("Module ", PageKind::Module),
    ];

    /// The kind a title announces, with the title after the announcing words.
    pub(crate) fn split(title: &str) -> Option<(PageKind, &str)> {
        Self::WORDS
            .iter()
            .find_map(|(word, kind)| title.strip_prefix(*word).map(|rest| (*kind, rest)))
    }
}

/// What a page's title and breadcrumb name: the declaration it documents and where it sits.
pub(crate) struct PageHeader {
    pub(crate) kind: PageKind,
    pub(crate) name: String,
    /// Names above this declaration in the breadcrumb (its namespace or module).
    pub(crate) owner: Vec<String>,
    /// Symbol id of the declaration, `Ns.Name` for a namespace member.
    pub(crate) id: String,
    /// `<T extends X>` as printed after the name in the title.
    pub(crate) generics: Option<String>,
    pub(crate) is_abstract: bool,
    pub(crate) is_const: bool,
    /// Every tag label printed in the title (`Abstract`, `Const`, `Internal`...).
    pub(crate) labels: Labels,
}

impl PageHeader {
    /// The title heading of a page.
    const TITLE: &'static str = "div.tsd-page-title h1";
    /// The breadcrumb items above the title.
    const CRUMBS: &'static str = "div.tsd-page-title ul.tsd-breadcrumb li";

    /// Reads the header from the page root; none when the title announces no declaration.
    pub(crate) fn read(root: Node<'_>) -> Option<Self> {
        let h1 = root.first(Self::TITLE)?;
        let title = text_outside(h1, &["code"]);
        let (kind, rest) = PageKind::split(&title)?;
        let labels = Labels::of(h1);
        let crumbs: Vec<String> = root
            .all(Self::CRUMBS)
            .into_iter()
            .map(|e| e.text())
            .collect();
        let (owner, name) = match crumbs.split_last() {
            Some((last, above)) => (above.to_vec(), last.clone()),
            None => (
                vec![],
                rest.split('<').next().unwrap_or("").trim().to_string(),
            ),
        };
        if name.is_empty() {
            return None;
        }
        let generics = rest
            .trim()
            .strip_prefix(name.as_str())
            .map(str::trim)
            .filter(|g| g.starts_with('<'))
            .map(str::to_string);
        let id = owner
            .iter()
            .chain(once(&name))
            .cloned()
            .collect::<Vec<_>>()
            .join(".");
        let (is_abstract, is_const) = (labels.has("Abstract"), labels.has("Const"));
        Some(Self {
            kind,
            name,
            owner,
            id,
            generics,
            is_abstract,
            is_const,
            labels,
        })
    }

    /// The owner path joined with dots, or none for a top-level declaration.
    pub(crate) fn parent(&self) -> Option<String> {
        (!self.owner.is_empty()).then(|| self.owner.join("."))
    }
}

/// The label tags a TypeDoc title or member heading prints: `Static`, `Abstract`, `Internal`...
#[derive(Default, Clone)]
pub(crate) struct Labels(pub(crate) Vec<String>);

impl Labels {
    /// The labels TypeDoc prints that become modifier words, in modifier order.
    const MODIFIERS: &'static [(&'static str, &'static str)] = &[
        ("Static", "static"),
        ("Abstract", "abstract"),
        ("Readonly", "readonly"),
        ("Optional", "optional"),
    ];

    /// The labels TypeDoc prints that become doc annotations.
    const ANNOTATIONS: &'static [(&'static str, &'static str)] = &[
        ("Internal", "@internal"),
        ("Alpha", "@alpha"),
        ("Beta", "@beta"),
    ];

    /// The label tags (`code.tsd-tag`) directly inside the element, in order.
    pub(crate) fn of(element: Node<'_>) -> Self {
        Self(
            direct_children(element, "code.tsd-tag")
                .into_iter()
                .map(|c| c.text())
                .collect(),
        )
    }

    /// Whether the label is printed.
    pub(crate) fn has(&self, label: &str) -> bool {
        self.0.iter().any(|t| t == label)
    }

    /// The modifier words of the printed labels, in modifier order.
    pub(crate) fn modifiers(&self) -> Vec<String> {
        Self::MODIFIERS
            .iter()
            .filter(|(tag, _)| self.has(tag))
            .map(|(_, m)| m.to_string())
            .collect()
    }

    /// The annotations of the printed labels, in the order they are printed.
    pub(crate) fn annotations(&self) -> Vec<String> {
        self.0
            .iter()
            .filter_map(|l| {
                Self::ANNOTATIONS
                    .iter()
                    .find(|&&(tag, _)| tag == l.as_str())
                    .map(|(_, a)| a.to_string())
            })
            .collect()
    }
}

/// The doc comment of one declaration or member: its text, deprecation, annotations and
/// `@internal` flag.
#[derive(Default, Clone)]
pub(crate) struct DocText {
    pub(crate) docs: Option<String>,
    pub(crate) deprecated: Option<Deprecation>,
    pub(crate) internal: bool,
    pub(crate) annotations: Vec<String>,
}

impl DocText {
    /// Reads comment blocks. `labels` are the modifier labels printed with the declaration: next to
    /// a member's description, or in a page title. Every block is read, since TypeDoc puts
    /// `@deprecated` in a block of its own; a tag block (`tsd-tag*`) is never text.
    pub(crate) fn read(blocks: &[Node<'_>], labels: &Labels) -> Self {
        let children: Vec<Node> = blocks.iter().flat_map(|b| b.children()).collect();
        let deprecated = children
            .iter()
            .filter(|c| c.has_class("tsd-tag-deprecated"))
            .last()
            .map(|c| Deprecation {
                message: c.first("p").map(|e| e.text()).filter(|m| !m.is_empty()),
                since: None,
                for_removal: false,
            });
        let parts: Vec<String> = children
            .iter()
            .filter(|c| !has_class_prefix(**c, "tsd-tag"))
            .map(|c| c.text())
            .filter(|t| !t.is_empty())
            .collect();
        let annotations = labels.annotations();
        let internal = annotations.iter().any(|a| a == "@internal");
        Self {
            docs: (!parts.is_empty()).then(|| parts.join("\n\n")),
            deprecated,
            internal,
            annotations,
        }
    }
}

/// The relation a note names; each one is stored on the symbol under its own key.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Relation {
    InheritedFrom,
    Overwrites,
    ImplementationOf,
}

impl Relation {
    /// The prefixes TypeDoc prints before a label, with the relation each one means.
    const PREFIXES: [(&'static str, Relation); 3] = [
        ("Inherited from ", Relation::InheritedFrom),
        ("Overrides ", Relation::Overwrites),
        ("Implementation of ", Relation::ImplementationOf),
    ];

    /// The `ext` key the relation's label is stored under.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::InheritedFrom => "inherited_from",
            Self::Overwrites => "overwrites",
            Self::ImplementationOf => "implementation_of",
        }
    }
}

/// One relation note as read: the relation and the label it names.
#[derive(Clone)]
pub(crate) struct RelationNote {
    pub(crate) relation: Relation,
    pub(crate) label: String,
}

impl RelationNote {
    /// The note a paragraph states, when it starts with one of the relation prefixes.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        Relation::PREFIXES.iter().find_map(|(prefix, relation)| {
            text.strip_prefix(prefix).map(|rest| Self {
                relation: *relation,
                label: rest.trim_end_matches('.').to_string(),
            })
        })
    }
}

/// One supertype as a page lists it: its relation, its text and the page names its links name.
pub(crate) struct SuperRef {
    pub(crate) relation: String,
    pub(crate) text: String,
    pub(crate) targets: Vec<String>,
}

impl SuperRef {
    /// Reads one list item. A link's target is the page name in its `.html` address.
    pub(crate) fn read(relation: &str, li: Node<'_>) -> Self {
        let targets = li
            .all("a")
            .into_iter()
            .filter_map(|a| a.attr("href").map(str::to_string))
            .filter_map(|h| {
                h.rsplit('/')
                    .next()?
                    .strip_suffix(".html")
                    .map(str::to_string)
            })
            .collect();
        Self {
            relation: relation.into(),
            text: text_outside(li, &["ul"]),
            targets,
        }
    }
}

/// What one object entry carries: the parsed signature, its placement, doc tags and location.
#[derive(Default)]
pub(crate) struct TsSig {
    pub(crate) sig: SigText,
    /// `name = value` parameter defaults, read from the signature's description.
    pub(crate) defaults: Vec<(String, String)>,
    pub(crate) parent: Option<String>,
    pub(crate) visibility: Option<Visibility>,
    pub(crate) modifiers: Vec<String>,
    pub(crate) deprecated: Option<Deprecation>,
    pub(crate) internal: bool,
    pub(crate) annotations: Vec<String>,
    pub(crate) location: Option<Location>,
    /// `Inherited from`-style notes: the relation and the label it names.
    pub(crate) notes: Vec<RelationNote>,
    pub(crate) supertypes: Vec<SuperRef>,
    /// `get`, `set` or `get/set` on a property merged from accessors.
    pub(crate) accessor: Option<&'static str>,
    /// The package title of the page, on every entry of the page.
    pub(crate) package: Option<String>,
    /// Why an unresolved note could not be read into a symbol.
    pub(crate) reason: Option<String>,
}

impl TsSig {
    /// This data placed at an owner, with a visibility and modifiers.
    pub(crate) fn placed(
        self,
        parent: Option<String>,
        visibility: Visibility,
        modifiers: Vec<String>,
    ) -> Self {
        Self {
            parent,
            visibility: Some(visibility),
            modifiers,
            ..self
        }
    }
}

/// One signature read from a member section or a function page, with everything read beside it.
pub(crate) struct SignatureEntry {
    /// The `tsd-kind-*` class of the name, or the kind a leading `get`, `set` or `new` implies.
    pub(crate) kind: Option<String>,
    pub(crate) sig: SigText,
    pub(crate) doc: DocText,
    pub(crate) location: Option<Location>,
    pub(crate) relations: Vec<RelationNote>,
    pub(crate) defaults: Vec<(String, String)>,
}

impl SignatureEntry {
    /// Whether the signature is a getter or setter, which merge into one property.
    pub(crate) fn is_accessor(&self) -> bool {
        matches!(
            self.kind.as_deref(),
            Some(super::declaration::SignatureSlot::GET | super::declaration::SignatureSlot::SET)
        )
    }

    /// The kind of entry a member signature becomes, once accessors are merged out.
    pub(crate) fn member_kind(&self) -> &'static str {
        use super::declaration::SignatureSlot;
        match self.kind.as_deref() {
            Some(SignatureSlot::ENUM_MEMBER) => "enum_case",
            Some(SignatureSlot::CONSTRUCTOR) => "constructor",
            Some(SignatureSlot::PROPERTY) => "property",
            _ if self.sig.params.is_some() => "method",
            _ => "property",
        }
    }
}

/// An object entry named by `name` rather than by the last segment of its path.
pub(crate) fn named(
    kind: &'static str,
    name: &str,
    path: String,
    labels: Vec<String>,
    sig: TsSig,
) -> Entry<TsSig> {
    Entry {
        name: name.to_string(),
        ..Entry::new(kind, path, labels, sig)
    }
}

/// An unresolved note: a page or member the reader could not turn into a symbol.
pub(crate) fn unresolved(path: &str, reason: &str) -> Entry<TsSig> {
    named(
        "unresolved",
        path,
        path.to_string(),
        vec![],
        TsSig {
            reason: Some(reason.to_string()),
            ..Default::default()
        },
    )
}

/// The entry of one signature read from a member section or a function page, with its doc comment,
/// location and relation notes.
pub(crate) fn signature_entry(
    kind: &'static str,
    name: &str,
    path: String,
    read: SignatureEntry,
) -> Entry<TsSig> {
    let SignatureEntry {
        sig,
        doc,
        location,
        relations,
        defaults,
        ..
    } = read;
    let data = TsSig {
        sig,
        defaults,
        location,
        notes: relations,
        deprecated: doc.deprecated.clone(),
        internal: doc.internal,
        annotations: doc.annotations.clone(),
        ..Default::default()
    };
    Entry {
        docs: doc.docs,
        ..named(kind, name, path, vec![], data)
    }
}

/// The entry of a page itself: its id, owner, doc comment and location.
pub(crate) fn page(
    kind: &'static str,
    p: &PageHeader,
    doc: &DocText,
    location: Option<Location>,
) -> Entry<TsSig> {
    let data = TsSig {
        parent: p.parent(),
        visibility: Some(Visibility::Public),
        location,
        deprecated: doc.deprecated.clone(),
        internal: doc.internal,
        annotations: doc.annotations.clone(),
        ..Default::default()
    };
    Entry {
        name: p.name.clone(),
        docs: doc.docs.clone(),
        ..Entry::new(kind, p.id.clone(), p.labels.0.clone(), data)
    }
}

/// The entry with its placement set: its owner, visibility and modifiers.
pub(crate) fn place(
    entry: Entry<TsSig>,
    parent: Option<String>,
    visibility: Visibility,
    modifiers: Vec<String>,
) -> Entry<TsSig> {
    Entry {
        sig: entry.sig.placed(parent, visibility, modifiers),
        ..entry
    }
}
