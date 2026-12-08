//! One DocFX type page. The page spec names every element the reader takes from the article:
//! the uid, the title, the namespace and assembly headings, the inheritance and implements lists,
//! the syntax block, the type parameters and the summary, the cross-reference links, and each
//! member section with its member headings, their "View Source" links and enum case table. The
//! type's own "View Source" link sits in the page's side bar, outside the article. `TypePage` and
//! `Entry` are the views that give those values their .NET meaning.

use crate::base::convert::Scope;
use crate::base::html::spec::{Field, Member, PageSpec, PageValues, Read, Record, Section, Values};
use crate::base::html::{Node, Page};
use crate::languages::dotnet::types::Types;
use crate::model::Location;
use scraper::ElementRef;
use std::collections::BTreeMap;

/// The side bar of the page: the type's "View Source" link, the one whose target names a line.
const AFFIX: Record = Record::new(&[Field::within(
    "source",
    "div.contribution a[href*='#L']",
    Read::Attr("href"),
)]);

/// The names of a type parameter table.
const NAMES: Field = Field::within("names", "span.parametername", Read::Text).many();

/// The text of an element.
const TEXT: Field = Field::itself("text", Read::Text);

/// A member heading with a uid, and what follows it up to the next member: its declaration,
/// its type parameter table and its summary.
const MEMBER: Section = Section::new(
    "h4[data-uid]",
    "member",
    Record::new(&[
        Field::itself("uid", Read::Attr("data-uid")),
        Field::itself("source", Read::With(Entry::source)),
    ]),
)
.nested_by_heading(&[
    Section::new(
        "h5.declaration + .codewrapper pre",
        "decl",
        Record::new(&[Field::itself("text", Read::With(TypePage::code))]),
    ),
    Section::new(
        "h5.typeParameters + table",
        "tparams",
        Record::new(&[NAMES]),
    ),
    Section::new("div.summary", "docs", Record::new(&[TEXT])),
]);

/// An enum's case table, right after its section heading: the first cell of each row.
const CASES: Section = Section::new(
    "h3 + table",
    "cases",
    Record::new(&[Field::within("names", "td:first-child", Read::Text).many()]),
);

/// The page's article: the type's own values, its cross-reference links, and its member
/// sections, each section heading with the members and the case table that follow it.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::itself("uid", Read::Attr("data-uid")),
        Field::within("title", "h1", Read::Text),
        Field::within("headings", "h6", Read::Text).many(),
        Field::within(
            "bases",
            "div.inheritance > div:not(:has(span.xref), div:has(span.xref) ~ div)",
            Read::Text,
        )
        .many(),
        Field::within("implements", "div.implements > div", Read::Text).many(),
        Field::within(
            "decl",
            "h5[id$=_syntax] + .codewrapper pre",
            Read::With(TypePage::code),
        ),
        Field::within(
            "names",
            "h5.typeParameters:not(h3 ~ *) + table span.parametername",
            Read::Text,
        )
        .many(),
        Field::within("docs", "div.summary:not(h3 ~ *)", Read::Text).many(),
    ]),
    &[
        Section::new(
            "a.xref",
            "link",
            Record::new(&[TEXT, Field::itself("href", Read::Attr("href"))]),
        ),
        Section::new(
            "h3",
            "section",
            Record::new(&[Field::itself("id", Read::Attr("id"))]),
        )
        .nested_by_heading(&[MEMBER, CASES]),
    ],
)
.requiring(&["uid", "title"]);

/// A class, struct, interface, enum or delegate page as read.
pub(crate) struct TypePage {
    /// The kind the title names, such as `class`.
    kind: &'static str,
    /// The values the spec read.
    values: PageValues,
    /// The values of the side bar.
    affix: Values,
    /// The uid each link text on the page points at; the first link of a text wins, and the
    /// type's own name comes last.
    links: BTreeMap<String, String>,
}

impl TypePage {
    /// The Microsoft Learn API reference, whose links are lower case.
    const LEARN: &'static str = "https://learn.microsoft.com/dotnet/api/";

    /// Reads one page; none when it is no type page.
    pub(crate) fn read(text: &str) -> Option<Self> {
        let page = Page::parse(text);
        let values = PAGE.read(Node(page.root()).first("article.content")?)?;
        let title = values.own.text("title")?;
        let kind = match title.split_once(' ').map_or(title, |(word, _)| word) {
            "Class" => "class",
            "Struct" => "struct",
            "Interface" => "interface",
            "Enum" => "enum",
            "Delegate" => "delegate",
            _ => return None,
        };
        let uid = values.own.text("uid")?;
        let own = uid.rsplit('.').next().unwrap_or(uid).split('`').next();
        let links = values
            .of_kind("link")
            .into_iter()
            .filter_map(|link| {
                let text = link.values.text("text")?;
                let word = text.chars().all(|c| c.is_alphanumeric() || c == '_');
                let target = Self::target(link.values.text("href")?, text)?;
                (word && !text.is_empty()).then(|| (text.to_string(), target))
            })
            .chain([(own.unwrap_or("").to_string(), uid.to_string())])
            .rev()
            .collect();
        Some(Self {
            kind,
            values,
            affix: AFFIX.read(Node(page.root()), None),
            links,
        })
    }

    /// The place a "View Source" link names, as DocFX writes it for a GitHub repository:
    /// `https://github.com/o/r/blob/main/src/Box.cs/#L12` is line 12 of `src/Box.cs`, relative to
    /// the repository root. The branch is taken to be one path segment. None for another form.
    fn place(href: &str) -> Option<Location> {
        let (_, path) = href.split_once("/blob/")?.1.split_once('/')?;
        let (file, line) = path.split_once("#L")?;
        Some(Location {
            file: file.trim_end_matches('/').to_string(),
            line: Some(line.split('-').next()?.parse().ok()?),
        })
    }

    /// Where the type is declared, from the side bar's "View Source" link; none without one.
    pub(crate) fn location(&self) -> Option<Location> {
        Self::place(self.affix.text("source")?)
    }

    /// The trimmed code of a `pre` block.
    fn code(pre: Node<'_>) -> Option<String> {
        Some(pre.raw_text().trim().to_string())
    }

    /// The uid a link points at, from its href and its text. A page of the same folder is named
    /// after its uid, with the arity `` `N `` written `-N`. A Microsoft Learn link is lower case,
    /// so its namespaces are capitalized and its last segment takes the link text's case.
    fn target(href: &str, text: &str) -> Option<String> {
        let href = href.split('#').next().unwrap_or("");
        if let Some(path) = href.strip_prefix(Self::LEARN) {
            let (stem, arity) = Self::arity(path);
            let (last, namespace) = stem
                .rsplit_once('.')
                .map_or((stem, None), |(n, l)| (l, Some(n)));
            let capitalize = |s: &str| -> String {
                let first = s.chars().take(1).flat_map(char::to_uppercase);
                first.chain(s.chars().skip(1)).collect()
            };
            let last = if last.eq_ignore_ascii_case(text) {
                text.to_string()
            } else {
                capitalize(last)
            };
            let namespace = namespace.map(|n| n.split('.').map(capitalize).collect::<Vec<_>>());
            let path = namespace.into_iter().flatten().chain([last + &arity]);
            return Some(path.collect::<Vec<_>>().join("."));
        }
        let local = href
            .strip_suffix(".html")
            .filter(|_| !href.contains("://"))?;
        let (stem, arity) = Self::arity(local);
        Some(stem.to_string() + &arity)
    }

    /// `Name-2` split into `Name` and the arity `` `2 ``; without a numeric suffix the arity is
    /// empty.
    fn arity(s: &str) -> (&str, String) {
        match s.rsplit_once('-') {
            Some((base, n)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => {
                (base, format!("`{n}"))
            }
            _ => (s, String::new()),
        }
    }

    /// The type's uid.
    pub(crate) fn uid(&self) -> &str {
        self.values.own.text("uid").unwrap_or("")
    }

    /// The kind the title names: `class`, `struct`, `interface`, `enum` or `delegate`.
    pub(crate) fn kind(&self) -> &'static str {
        self.kind
    }

    /// The value of the last heading that starts with `label`, such as `Namespace:`.
    fn heading(&self, label: &str) -> Option<&str> {
        let headings = self.values.own.list("headings").iter();
        let value = headings
            .filter_map(|h| h.strip_prefix(label))
            .next_back()?
            .trim();
        (!value.is_empty()).then_some(value)
    }

    /// The namespace the page names.
    pub(crate) fn namespace(&self) -> Option<&str> {
        self.heading("Namespace:")
    }

    /// The assembly the page names, without its `.dll`.
    pub(crate) fn assembly(&self) -> Option<&str> {
        let assembly = self.heading("Assembly:")?.trim_end_matches(".dll");
        (!assembly.is_empty()).then_some(assembly)
    }

    /// The uids of the types a list names, resolved through the page's links.
    fn named(&self, field: &str) -> Vec<String> {
        let list = self.values.own.list(field).iter();
        list.map(|text| Types::uid(text, &self.links, &Scope::default()))
            .collect()
    }

    /// The base types, root first, up to the page's own type.
    pub(crate) fn bases(&self) -> Vec<String> {
        self.named("bases")
    }

    /// The interfaces the type implements.
    pub(crate) fn implements(&self) -> Vec<String> {
        self.named("implements")
    }

    /// The uid each link text on the page points at.
    pub(crate) fn links(&self) -> &BTreeMap<String, String> {
        &self.links
    }

    /// The C# declaration of the type.
    pub(crate) fn decl(&self) -> &str {
        self.values.own.text("decl").unwrap_or("")
    }

    /// The type's own type parameters.
    pub(crate) fn tparams(&self) -> &[String] {
        self.values.own.list("names")
    }

    /// The summary of the type.
    pub(crate) fn docs(&self) -> Option<&str> {
        let docs = self.values.own.list("docs").last()?;
        (!docs.is_empty()).then_some(docs)
    }

    /// The members of the page in page order: each member heading, with the kind its section
    /// names, and each case of an enum's field table.
    pub(crate) fn members(&self) -> Vec<Entry<'_>> {
        self.values
            .of_kind("section")
            .into_iter()
            .flat_map(|section| {
                let id = section.values.text("id").unwrap_or("");
                let kind = Self::section_kind(id);
                section.children.iter().flat_map(move |m| match m.kind {
                    "cases" if id == "fields" => {
                        m.values.list("names").iter().map(Entry::case).collect()
                    }
                    "cases" => vec![],
                    _ => vec![Entry::member(kind, m)],
                })
            })
            .collect()
    }

    /// The member kind a section heading's id names; none for a section the reader skips.
    fn section_kind(id: &str) -> Option<&'static str> {
        Some(match id {
            "constructors" => "constructor",
            "methods" => "method",
            "properties" => "property",
            "fields" => "field",
            "events" => "event",
            "operators" => "operator",
            _ => return None,
        })
    }
}

/// A member of a type page: a heading with its uid, or an enum case row, which has none.
pub(crate) struct Entry<'a> {
    /// The member kind, such as `method`; none under a section the reader does not know.
    pub(crate) kind: Option<&'static str>,
    /// The member's uid; none for an enum case.
    pub(crate) uid: Option<&'a str>,
    /// The C# declaration, or the text of an enum case row.
    pub(crate) decl: &'a str,
    /// The member's own type parameters.
    pub(crate) tparams: &'a [String],
    /// The member's summary.
    pub(crate) docs: Option<&'a str>,
    /// The target of the member's "View Source" link; none for an enum case.
    source: Option<&'a str>,
}

impl<'a> Entry<'a> {
    /// The target of the "View Source" link DocFX writes just before a member heading, past the
    /// overload anchor: the link, in one of the small spans there, whose target names a line.
    fn source(heading: Node<'_>) -> Option<String> {
        let before = heading
            .0
            .prev_siblings()
            .filter_map(ElementRef::wrap)
            .map(Node);
        let anchor = |n: &Node<'_>| n.tag() == "a" && n.attr("data-uid").is_some();
        let spans = before.skip_while(anchor).take_while(|n| n.tag() == "span");
        let links = spans.flat_map(|span| span.all("a[href*='#L']"));
        links
            .filter_map(|a| a.attr("href"))
            .next()
            .map(String::from)
    }

    /// Where the member is declared, from its "View Source" link; none without one.
    pub(crate) fn location(&self) -> Option<Location> {
        TypePage::place(self.source?)
    }

    /// A member heading of a section of kind `kind`, with what follows it.
    fn member(kind: Option<&'static str>, m: &'a Member) -> Self {
        let last = |of: &str| m.children_of(of).into_iter().last();
        let text = |of: &str| last(of).and_then(|c| c.values.text("text"));
        Self {
            kind,
            uid: m.values.text("uid"),
            decl: text("decl").unwrap_or(""),
            tparams: last("tparams").map_or(&[], |t| t.values.list("names")),
            docs: text("docs").filter(|d| !d.is_empty()),
            source: m.values.text("source"),
        }
    }

    /// An enum case row, named by its text.
    fn case(text: &'a String) -> Self {
        Self {
            kind: Some("field"),
            uid: None,
            decl: text,
            tparams: &[],
            docs: None,
            source: None,
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
