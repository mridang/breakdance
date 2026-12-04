//! Reads one DocFX type page: its article, the namespace and assembly headings, the inheritance
//! lists, the cross-reference links, and the sections that hold the declaration, the docs and the
//! members.

use crate::base::html::{Links as CoreLinks, Node, rows};
use crate::languages::dotnet::model::{Item, Links, Sig};
use crate::languages::dotnet::signature::{link_uid, type_uid};
use scraper::Html;

/// The article that holds a type page's content.
const ARTICLE: &str = "article.content";
/// The page title, which names the kind of type.
const TITLE: &str = "h1";
/// The headings that carry the namespace and assembly values.
const VALUE_HEADINGS: &str = "h6";
/// The base types of a type, in the inheritance list.
const INHERITANCE: &str = "div.inheritance > div";
/// The cross-reference span that ends the inheritance list at a linked type.
const XREF: &str = "span.xref";
/// The interfaces a type implements.
const IMPLEMENTS: &str = "div.implements > div";
/// The cross-reference links of the page.
const XREF_LINKS: &str = "a.xref";
/// The elements read in page order: section headings, member headings, announcements, the
/// declaration and syntax blocks, the type parameter tables, enum case tables and the docs.
const SECTIONS: &str = "h3, h4, h5, pre, table, div.summary";
/// The names in a type parameter table.
const TYPE_PARAM_NAME: &str = "span.parametername";
/// The rows of an enum case table.
const ROW: &str = "tr";
/// The first cell of an enum case row, which names the case.
const FIRST_CELL: &str = "td:first-child";

/// The cross-reference links of a type page: a link resolves to the uid its href and text name.
struct CrefLinks;

impl CoreLinks for CrefLinks {
    /// The uid of the link, or none when its href does not name a page of the docs.
    fn name(&self, link: Node<'_>) -> Option<String> {
        link_uid(link.attr("href")?, &link.text())
    }
}

/// The text of an element trimmed at both ends, with its inner whitespace kept as written. The
/// shared `Node::text` collapses whitespace, which would change a declaration's layout.
fn raw_text(el: Node<'_>) -> String {
    el.0.text().collect::<String>().trim().to_string()
}

/// Reads a DocFX type page into its type item. `None` when the page has no article, or its title
/// is not a class, struct, interface, enum or delegate.
pub(crate) fn read(doc: &Html) -> Option<Item> {
    let article = Node(doc.root_element()).first(ARTICLE)?;
    let uid = article.attr("data-uid")?.to_string();
    let title = article.first(TITLE)?.text();
    let kind = match title.split_once(' ').map_or(title.as_str(), |(k, _)| k) {
        "Class" => "class",
        "Struct" => "struct",
        "Interface" => "interface",
        "Enum" => "enum",
        "Delegate" => "delegate",
        _ => return None,
    };
    let links = Links::new(page_links(article, &uid));
    let bases = bases(article, &links);
    let implements = implements(article, &links);
    let body = sections(article);
    Some(Item {
        kind,
        path: uid.clone(),
        bases,
        docs: Some(body.docs),
        sig: Sig {
            uid: Some(uid),
            decl: body.decl,
            tparams: body.tparams,
            namespace: heading_value(article, "Namespace:", false),
            assembly: heading_value(article, "Assembly:", true),
            implements,
            links,
        },
        members: body.members,
    })
}

/// The value of the last `h6` heading that starts with `label`, trimmed. With `strip_dll`, a
/// trailing `.dll` is dropped too. Empty when no heading has the label.
fn heading_value(article: Node<'_>, label: &str, strip_dll: bool) -> String {
    article
        .all(VALUE_HEADINGS)
        .into_iter()
        .filter_map(|h| {
            h.text().strip_prefix(label).map(|v| {
                let v = v.trim();
                if strip_dll {
                    v.trim_end_matches(".dll").to_string()
                } else {
                    v.to_string()
                }
            })
        })
        .last()
        .unwrap_or_default()
}

/// The base types, root first. The list stops at the first linked type, which is the page's own
/// type or one of its neighbours.
fn bases(article: Node<'_>, links: &Links) -> Vec<String> {
    article
        .all(INHERITANCE)
        .into_iter()
        .take_while(|d| !d.has(XREF))
        .map(|d| type_uid(&d.text(), links, &[]))
        .collect()
}

/// The implemented interfaces, as uids.
fn implements(article: Node<'_>, links: &Links) -> Vec<String> {
    article
        .all(IMPLEMENTS)
        .into_iter()
        .map(|d| type_uid(&d.text(), links, &[]))
        .collect()
}

/// The link pairs of a type page: each cross-reference link by its link text, then the page's own
/// type by its name. Only alphanumeric link texts with a resolvable href count.
fn page_links(article: Node<'_>, uid: &str) -> Vec<(String, String)> {
    article
        .all(XREF_LINKS)
        .into_iter()
        .filter_map(|a| {
            let text = a.text();
            if text.is_empty() || !text.chars().all(|c| c.is_alphanumeric() || c == '_') {
                return None;
            }
            let target = CrefLinks.name(a)?;
            Some((text, target))
        })
        .chain([(own_name(uid), uid.to_string())])
        .collect()
}

/// The page's own type name: the last segment of its uid, without generic arity.
fn own_name(uid: &str) -> String {
    uid.rsplit('.')
        .next()
        .unwrap_or(uid)
        .split('`')
        .next()
        .unwrap_or("")
        .to_string()
}

/// The kind of member a section heading id names; other headings open no member section.
#[derive(Clone, Copy, PartialEq)]
enum SectionKind {
    /// The `constructors` section.
    Constructor,
    /// The `methods` section.
    Method,
    /// The `properties` section.
    Property,
    /// The `fields` section.
    Field,
    /// The `events` section.
    Event,
    /// The `operators` section.
    Operator,
}

impl SectionKind {
    /// The section a heading id names.
    fn of(id: &str) -> Option<Self> {
        Some(match id {
            "constructors" => Self::Constructor,
            "methods" => Self::Method,
            "properties" => Self::Property,
            "fields" => Self::Field,
            "events" => Self::Event,
            "operators" => Self::Operator,
            _ => return None,
        })
    }

    /// The member kind the section holds, as the shared model names it.
    fn kind(self) -> &'static str {
        match self {
            Self::Constructor => "constructor",
            Self::Method => "method",
            Self::Property => "property",
            Self::Field => "field",
            Self::Event => "event",
            Self::Operator => "operator",
        }
    }
}

/// What an `h5` heading says the next `pre` or `table` holds.
#[derive(Clone, Copy, Default, PartialEq)]
enum Pending {
    /// Nothing is announced.
    #[default]
    Nothing,
    /// The member's declaration.
    Decl,
    /// The type's syntax block.
    Syntax,
    /// The type parameter table.
    TypeParams,
    /// Anything else.
    Other,
}

impl Pending {
    /// What the `h5` heading opens.
    fn of(h5: Node<'_>) -> Self {
        if h5.has_class("declaration") {
            Self::Decl
        } else if h5.attr("id").is_some_and(|i| i.ends_with("_syntax")) {
            Self::Syntax
        } else if h5.has_class("typeParameters") {
            Self::TypeParams
        } else {
            Self::Other
        }
    }
}

/// The body of a type page while its sections are read in order.
#[derive(Default)]
struct Walk {
    /// The declaration of the type.
    decl: String,
    /// The docs of the type.
    docs: String,
    /// The type parameters of the type.
    tparams: Vec<String>,
    /// The members read so far, in page order.
    members: Vec<Item>,
    /// The member section the last `h3` opened.
    section: Option<SectionKind>,
    /// The index of the member the last `h4` opened.
    current: Option<usize>,
    /// What the last `h5` announced.
    pending: Pending,
}

/// Reads the type's declaration, docs, type parameters and members from its sections. Each `h3`
/// opens a section, each `h4` with a `data-uid` opens a member, and an `h5` says what the next
/// `pre` or `table` belongs to.
fn sections(article: Node<'_>) -> Walk {
    article
        .all(SECTIONS)
        .into_iter()
        .fold(Walk::default(), step)
}

/// Reads one section element into the walk.
fn step(w: Walk, el: Node<'_>) -> Walk {
    match el.tag() {
        "h3" => Walk {
            section: SectionKind::of(el.attr("id").unwrap_or("")),
            current: None,
            pending: Pending::Nothing,
            ..w
        },
        "h4" => match el.attr("data-uid") {
            None => w,
            Some(uid) => {
                let kind = w.section.map_or("", SectionKind::kind);
                let current = Some(w.members.len());
                Walk {
                    members: w.members.into_iter().chain([heading(uid, kind)]).collect(),
                    current,
                    pending: Pending::Nothing,
                    ..w
                }
            }
        },
        "h5" => Walk {
            pending: Pending::of(el),
            ..w
        },
        "pre" => {
            let (pending, w) = take_pending(w);
            match pending {
                Pending::Decl => match w.current {
                    Some(i) => Walk {
                        members: update(w.members, i, |m| Item {
                            sig: Sig {
                                decl: raw_text(el),
                                ..m.sig
                            },
                            ..m
                        }),
                        ..w
                    },
                    None => w,
                },
                Pending::Syntax => Walk {
                    decl: raw_text(el),
                    ..w
                },
                _ => w,
            }
        }
        "table" => {
            let (pending, w) = take_pending(w);
            if pending == Pending::TypeParams {
                let names: Vec<String> = el
                    .all(TYPE_PARAM_NAME)
                    .into_iter()
                    .map(Node::text)
                    .collect();
                match w.current {
                    Some(i) => Walk {
                        members: update(w.members, i, |m| Item {
                            sig: Sig {
                                tparams: names.clone(),
                                ..m.sig
                            },
                            ..m
                        }),
                        ..w
                    },
                    None => Walk {
                        tparams: names,
                        ..w
                    },
                }
            } else if pending == Pending::Nothing
                && w.current.is_none()
                && w.section == Some(SectionKind::Field)
            {
                let cases: Vec<Item> = rows(el, ROW, FIRST_CELL)
                    .into_iter()
                    .flatten()
                    .map(|td| case(td.text()))
                    .collect();
                Walk {
                    members: w.members.into_iter().chain(cases).collect(),
                    ..w
                }
            } else {
                w
            }
        }
        _ => {
            let text = el.text();
            match w.current {
                Some(i) => Walk {
                    members: update(w.members, i, |m| Item {
                        docs: Some(text.clone()),
                        ..m
                    }),
                    ..w
                },
                None => Walk { docs: text, ..w },
            }
        }
    }
}

/// The pending announcement and the walk with it cleared.
fn take_pending(w: Walk) -> (Pending, Walk) {
    (
        w.pending,
        Walk {
            pending: Pending::Nothing,
            ..w
        },
    )
}

/// The list with the item at `i` replaced by `f` applied to it.
fn update(members: Vec<Item>, i: usize, f: impl Fn(Item) -> Item) -> Vec<Item> {
    members
        .into_iter()
        .enumerate()
        .map(|(j, m)| if j == i { f(m) } else { m })
        .collect()
}

/// A member under a heading with a uid; its declaration comes later on the page.
fn heading(uid: &str, kind: &'static str) -> Item {
    Item {
        kind,
        path: uid.to_string(),
        bases: vec![],
        docs: Some(String::new()),
        sig: Sig {
            uid: Some(uid.to_string()),
            ..Default::default()
        },
        members: vec![],
    }
}

/// An enum case row: a field named by its declaration text, with no uid of its own.
fn case(decl: String) -> Item {
    Item {
        kind: "field",
        path: decl.clone(),
        bases: vec![],
        docs: Some(String::new()),
        sig: Sig {
            decl,
            ..Default::default()
        },
        members: vec![],
    }
}
