//! One TypeDoc declaration page. The page spec names every element the reader takes: the title,
//! its labels, the breadcrumb, the package link, the page's own comments, sources and declaration
//! signature, and the member sections, overloads, index signatures and supertypes it lists. Each
//! member section holds its listed signatures as nested slots. `TsPage`, `MemberSection`, `Slot`
//! and `Super` are views that give those values their TypeScript meaning.

use super::doc::{Doc, Labels};
use crate::base::html::spec::{Field, Member, PageSpec, PageValues, Read, Record, Section, Values};
use crate::base::html::{Node, Page};
use crate::languages::typescript::signature::SigText;
use crate::model::{Kind, Location, Visibility};

/// Containers whose content belongs to a member of the page, not to the page itself.
const MEMBER_SCOPES: &str = ".tsd-member, .tsd-member-group, .tsd-description, .tsd-signatures, \
    .tsd-index-group, .tsd-hierarchy";

/// The page's own doc comment blocks.
const COMMENTS: &str = "div.col-content div.tsd-comment.tsd-typography";

/// The page's declaration signature.
const DECLARATION: &str = "div.col-content > div.tsd-signature";

/// The items of the type parameter list the page prints for its own declaration, such as
/// `T extends object = Foo`. A class page prints no declaration signature, so this list is where
/// its bounds and defaults are.
const TYPE_PARAMETERS: &str =
    "div.col-content > section.tsd-panel > ul.tsd-type-parameter-list > li";

/// A slot's signature block.
const SIGNATURE: &str = ":scope > div.tsd-signature";

/// A slot's doc comment blocks: in its description, or right inside it when it has none.
const SLOT_COMMENTS: &str = ":scope > div.tsd-description > div.tsd-comment, \
    :scope > div.tsd-comment";

/// A slot's sources: its location items and its relation notes.
const SLOT_SOURCES: &str = ":scope > div.tsd-description > aside.tsd-sources > ul > li, \
    :scope > div.tsd-description > aside.tsd-sources > p, \
    :scope > aside.tsd-sources > ul > li, :scope > aside.tsd-sources > p";

/// A slot's parameter list items.
const PARAMETERS: &str = ":scope > div.tsd-description > div.tsd-parameters > \
    ul.tsd-parameter-list > li, :scope > div.tsd-parameters > ul.tsd-parameter-list > li";

/// A slot's labels.
const SLOT_LABELS: &str = ":scope > div.tsd-description > code.tsd-tag, :scope > code.tsd-tag";

/// The signature text of a slot.
const TEXT: Field = Field::within("text", SIGNATURE, Read::Text);

/// The `tsd-kind-*` class of a slot's signature.
const KIND: Field = Field::within("kind", SIGNATURE, Read::With(Slot::kind));

/// The paragraphs of a slot's doc comment.
const DOCS: Field = Field::within("docs", SLOT_COMMENTS, Read::Each(Doc::parts)).many();

/// The deprecation messages of a slot's doc comment.
const DEPRECATED: Field =
    Field::within("deprecated", SLOT_COMMENTS, Read::With(Doc::deprecation)).many();

/// The labels a slot's description prints.
const LABELS: Field = Field::within("labels", SLOT_LABELS, Read::Text).many();

/// The location items and relation notes of a slot's sources.
const SOURCES: Field = Field::within("sources", SLOT_SOURCES, Read::With(Doc::source)).many();

/// The parameter defaults a slot's description prints, as `name = value`.
const DEFAULTS: Field = Field::within("defaults", PARAMETERS, Read::With(Slot::default)).many();

/// A signature slot: a list item of a member or of a function page.
const SLOT: Record = Record::new(&[TEXT, KIND, DOCS, DEPRECATED, LABELS, SOURCES, DEFAULTS]);

/// A member section: its heading, name and labels, its classes, whether it lists its
/// signatures, and the slot fields of the one signature it holds when it does not.
const MEMBER: Record = Record::new(&[
    Field::within("heading", "h3", Read::Raw),
    Field::within("name", "h3 > span", Read::Text),
    Field::within("tags", "h3 > code.tsd-tag", Read::Text).many(),
    Field::itself("classes", Read::Attr("class")),
    Field::within("listed", ":scope > ul.tsd-signatures", Read::Exists),
    TEXT,
    KIND,
    DOCS,
    DEPRECATED,
    LABELS,
    SOURCES,
    DEFAULTS,
]);

/// A supertype list item's text, without its nested lists.
const SUPER_TEXT: Field = Field::itself("text", Read::Text).skipping(&["ul"]);

/// The addresses of a supertype list item's links.
const TARGETS: Field = Field::within("targets", "a", Read::Attr("href")).many();

/// The hierarchy targets right below a hierarchy item.
const BELOW: Field = Field::within(
    "below",
    ":scope > ul > li > span.tsd-hierarchy-target",
    Read::Text,
)
.many();

/// The page: its title, labels, breadcrumb, package, own comments, sources and signature, then
/// its members, index signatures, overloads, hierarchy items and supertype panels.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("title", "div.tsd-page-title h1", Read::Text).skipping(&["h1 > code"]),
        Field::within("labels", "div.tsd-page-title h1 > code.tsd-tag", Read::Text).many(),
        Field::within(
            "crumbs",
            "div.tsd-page-title ul.tsd-breadcrumb li",
            Read::Text,
        )
        .many(),
        Field::within("package", "a.title", Read::Text),
        Field::within("docs", COMMENTS, Read::Each(Doc::parts))
            .many()
            .outside(MEMBER_SCOPES),
        Field::within("deprecated", COMMENTS, Read::With(Doc::deprecation))
            .many()
            .outside(MEMBER_SCOPES),
        Field::within(
            "sources",
            "div.col-content aside.tsd-sources > ul > li",
            Read::With(Doc::source),
        )
        .many()
        .outside(MEMBER_SCOPES),
        Field::within("signature", DECLARATION, Read::Text),
        Field::within("lines", DECLARATION, Read::Lines(&["br"])),
        Field::within("typeparams", TYPE_PARAMETERS, Read::Text).many(),
    ]),
    &[
        Section::new("section.tsd-member", "member", MEMBER)
            .requiring("heading")
            .nested(&[
                Section::new("section.tsd-member > ul.tsd-signatures > li", "slot", SLOT)
                    .requiring("text"),
            ]),
        Section::new("li.tsd-index-signature", "index", Record::new(&[TEXT])).requiring("text"),
        Section::new(
            "div.col-content > ul.tsd-signatures > li, div.col-content > section.tsd-panel > \
            ul.tsd-signatures > li:not(.tsd-index-signature)",
            "overload",
            SLOT,
        )
        .requiring("text"),
        Section::new(
            "li.tsd-hierarchy-item",
            "hierarchy",
            Record::new(&[SUPER_TEXT, TARGETS, BELOW]),
        ),
        Section::new(
            "section.tsd-panel",
            "panel",
            Record::new(&[Field::within("heading", "h4", Read::Text)]),
        )
        .nested(&[Section::new(
            "ul.tsd-hierarchy > li",
            "super",
            Record::new(&[SUPER_TEXT, TARGETS]),
        )]),
    ],
);

/// One TypeDoc declaration page: the kind and name its title and breadcrumb give, and the values
/// the spec read.
pub(crate) struct TsPage {
    /// The kind of declaration the title announces.
    kind: Kind,
    /// The word the title announces it with, such as `namespace` or `module`.
    word: &'static str,
    /// The declaration's name.
    name: String,
    /// The declaration's id: the breadcrumb joined with dots, `Ns.Name` for a namespace member.
    id: String,
    /// The breadcrumb above the name joined with dots, none for a top-level declaration.
    parent: Option<String>,
    /// The type parameter list printed after the name in the title.
    generics: Option<String>,
    /// The values the page spec read.
    values: PageValues,
}

impl TsPage {
    /// The words a title starts with, the kind each one announces, and the word it names.
    const KINDS: [(&'static str, Kind, &'static str); 8] = [
        ("Type Alias ", Kind::TypeAlias, "type_alias"),
        ("Class ", Kind::Class, "class"),
        ("Interface ", Kind::Interface, "interface"),
        ("Enumeration ", Kind::Enum, "enum"),
        ("Function ", Kind::Function, "function"),
        ("Variable ", Kind::Variable, "variable"),
        ("Namespace ", Kind::Other, "namespace"),
        ("Module ", Kind::Other, "module"),
    ];

    /// Reads one page, or none when its title announces no declaration. The name is the last
    /// breadcrumb, or without one the title's name before any `<`.
    pub(crate) fn read(text: &str) -> Option<Self> {
        let html = Page::parse(text);
        let values = PAGE.read(Node(html.root()))?;
        let title = values.own.text("title")?;
        let found = Self::KINDS.iter().find_map(|(lead, kind, word)| {
            Some((*kind, *word, title.strip_prefix(lead)?.to_string()))
        });
        let (kind, word, rest) = found?;
        let crumbs = values.own.list("crumbs");
        let (name, above) = match crumbs.split_last() {
            Some((last, above)) => (last.clone(), above.to_vec()),
            None => (rest.split('<').next()?.trim().to_string(), vec![]),
        };
        let after = rest.trim().strip_prefix(name.as_str()).map(str::trim);
        let generics = after.filter(|g| g.starts_with('<')).map(String::from);
        let constant = kind == Kind::Variable && Labels(values.own.list("labels")).has("Const");
        (!name.is_empty()).then(|| Self {
            kind: if constant { Kind::Constant } else { kind },
            word,
            id: [above.as_slice(), std::slice::from_ref(&name)]
                .concat()
                .join("."),
            parent: (!above.is_empty()).then(|| above.join(".")),
            name,
            generics,
            values,
        })
    }

    /// The kind the title announces; a variable labelled `Const` is a constant.
    pub(crate) fn kind(&self) -> Kind {
        self.kind
    }

    /// The word the title announces the declaration with, such as `namespace`.
    pub(crate) fn word(&self) -> &'static str {
        self.word
    }

    /// True for a class, interface or enum, which lists members.
    pub(crate) fn is_type(&self) -> bool {
        matches!(self.kind, Kind::Class | Kind::Interface | Kind::Enum)
    }

    /// True for a variable, constant or type alias, which a signature types.
    pub(crate) fn is_value(&self) -> bool {
        matches!(self.kind, Kind::Variable | Kind::Constant | Kind::TypeAlias)
    }

    /// The declaration's name.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The declaration's id.
    pub(crate) fn id(&self) -> String {
        self.id.clone()
    }

    /// The id of the namespace or module the declaration sits in.
    pub(crate) fn parent(&self) -> Option<String> {
        self.parent.clone()
    }

    /// The type parameter list the declaration prints after the name, with its bounds and
    /// defaults, or else the list the title prints, as a signature carrying only it.
    pub(crate) fn generics(&self) -> SigText {
        let declared = self
            .signature()
            .and_then(|text| SigText::declared_list(text, &self.name));
        let listed = self.values.own.list("typeparams");
        let listed = (!listed.is_empty()).then(|| format!("<{}>", listed.join(", ")));
        let tparams = declared.or(listed).or_else(|| self.generics.clone());
        SigText {
            tparams,
            ..SigText::default()
        }
    }

    /// The labels the title prints.
    pub(crate) fn labels(&self) -> Labels<'_> {
        Labels(self.values.own.list("labels"))
    }

    /// The page's own doc comment and sources, with the title's labels.
    pub(crate) fn doc(&self) -> Doc<'_> {
        Doc::new(&self.values.own, self.labels())
    }

    /// The title of the package the page links to.
    pub(crate) fn package(&self) -> Option<&str> {
        self.values.own.text("package")
    }

    /// The text of the page's declaration signature.
    pub(crate) fn signature(&self) -> Option<&str> {
        self.values.own.text("signature")
    }

    /// The call signatures an interface lists: the lines of its declaration signature that start
    /// with `(` or `<`, and the signatures of the list its page prints above its members, each
    /// when it parses to a parameter list.
    pub(crate) fn call_signatures(&self) -> Vec<(SigText, Option<Location>)> {
        let lines = self.values.own.text("lines").unwrap_or("").lines();
        let lines = lines.map(|line| line.trim().trim_end_matches(';').trim());
        let calls = lines.filter(|line| line.starts_with(['(', '<']));
        let printed = calls.map(|line| (SigText::parse(&format!("call{line}")), None));
        let listed = self.overloads().into_iter();
        let listed = listed.map(|slot| (slot.sig(), slot.doc().location()));
        printed
            .chain(listed)
            .filter(|(sig, _)| sig.params.is_some())
            .collect()
    }

    /// The member sections of the page, in page order.
    pub(crate) fn members(&self) -> Vec<MemberSection<'_>> {
        let found = self.values.of_kind("member").into_iter();
        found
            .map(|member| MemberSection { page: self, member })
            .collect()
    }

    /// The signatures of a function page, one per overload.
    pub(crate) fn overloads(&self) -> Vec<Slot<'_>> {
        let found = self.values.of_kind("overload").into_iter();
        found.map(|m| Slot(&m.values)).collect()
    }

    /// The index signatures the page lists.
    pub(crate) fn index_signatures(&self) -> Vec<SigText> {
        let found = self.values.of_kind("index").into_iter();
        found
            .map(|m| SigText::parse(m.values.text("text").unwrap_or("")))
            .collect()
    }

    /// The supertypes the page lists: the hierarchy items right above its own name, then the
    /// items of its `Extends` and `Implements` panels, each relation and text once.
    pub(crate) fn supertypes(&self) -> Vec<Super<'_>> {
        let items = self.values.of_kind("hierarchy").into_iter();
        let above = items.filter(|item| item.values.list("below").contains(&self.name));
        let ancestors = above.map(|item| Super("extends", &item.values));
        let panels = self.values.of_kind("panel").into_iter().flat_map(|panel| {
            let relation = match panel.values.text("heading") {
                Some("Extends") => "extends",
                Some("Implements") => "implements",
                _ => "",
            };
            let items = panel.children.iter().filter(move |_| !relation.is_empty());
            items.map(move |m| Super(relation, &m.values))
        });
        ancestors
            .chain(panels)
            .fold(vec![], |found: Vec<Super>, s| {
                let seen = found.iter().any(|f| f.0 == s.0 && f.text() == s.text());
                let added = (!seen).then_some(s);
                found.into_iter().chain(added).collect()
            })
    }
}

/// One member section of a class, interface or enum page.
#[derive(Clone, Copy)]
pub(crate) struct MemberSection<'a> {
    /// The page the member is on.
    page: &'a TsPage,
    /// The member's values, with its listed signatures nested.
    member: &'a Member,
}

impl<'a> MemberSection<'a> {
    /// The id of the page the member is on.
    pub(crate) fn owner(&self) -> String {
        self.page.id()
    }

    /// The name the heading gives, empty when it gives none.
    pub(crate) fn name(&self) -> &'a str {
        self.member.values.text("name").unwrap_or("")
    }

    /// The labels the heading prints.
    pub(crate) fn labels(&self) -> Labels<'a> {
        Labels(self.member.values.list("tags"))
    }

    /// The member's id before any parameter list: `#` joins an instance member of a class or
    /// interface, `.` a static member or a member of an enum.
    pub(crate) fn base(&self) -> String {
        let instance = matches!(self.page.kind, Kind::Class | Kind::Interface);
        let sep = if instance && !self.labels().has("Static") {
            '#'
        } else {
            '.'
        };
        format!("{}{sep}{}", self.page.id, self.name())
    }

    /// Private or protected when the section's classes or its labels say so, public otherwise.
    pub(crate) fn visibility(&self) -> Visibility {
        let classes = self.member.values.text("classes").unwrap_or("");
        let words = [
            ("Private", Visibility::Private),
            ("Protected", Visibility::Protected),
        ];
        let marked = words.into_iter().find(|(word, _)| {
            let class = format!("tsd-is-{}", word.to_lowercase());
            classes.split_whitespace().any(|c| c == class) || self.labels().has(word)
        });
        marked.map_or(Visibility::Public, |(_, visibility)| visibility)
    }

    /// The member's signatures: one per listed item, else the one the section holds itself.
    pub(crate) fn slots(&self) -> Vec<Slot<'a>> {
        let values = &self.member.values;
        let listed = self.member.children.iter().map(|m| Slot(&m.values));
        let own = values.text("text").map(|_| Slot(values));
        if values.flag("listed") {
            listed.collect()
        } else {
            own.into_iter().collect()
        }
    }
}

/// One signature of a member or a function page, with what its description says.
#[derive(Clone, Copy)]
pub(crate) struct Slot<'a>(&'a Values);

impl<'a> Slot<'a> {
    /// The `tsd-kind-*` class of a getter.
    pub(crate) const GET: &'static str = "tsd-kind-get-signature";
    /// The `tsd-kind-*` class of a setter.
    pub(crate) const SET: &'static str = "tsd-kind-set-signature";
    /// The `tsd-kind-*` class of a constructor.
    const CONSTRUCTOR: &'static str = "tsd-kind-constructor-signature";

    /// The first `tsd-kind-*` class among a signature's spans that names no parameter.
    fn kind(sig: Node<'_>) -> Option<String> {
        let spans = sig.all("span").into_iter();
        let classes =
            spans.flat_map(|s| s.0.value().classes().map(String::from).collect::<Vec<_>>());
        let parameters = ["tsd-kind-parameter", "tsd-kind-type-parameter"];
        classes
            .into_iter()
            .find(|c| c.starts_with("tsd-kind-") && !parameters.contains(&c.as_str()))
    }

    /// `name = value` for a parameter list item that prints a default. The description below the
    /// item is a `div` and is left out, since it can contain ` = ` and is not part of the default.
    fn default(li: Node<'_>) -> Option<String> {
        let name = li.first("span.tsd-kind-parameter")?.text();
        let signature = li.text_without(&["div"]);
        let (_, default) = signature.split_once(" = ")?;
        Some(format!("{name} = {}", default.trim()))
    }

    /// The signature's text, parsed.
    pub(crate) fn sig(&self) -> SigText {
        SigText::parse(self.0.text("text").unwrap_or(""))
    }

    /// The signature's `tsd-kind-*` class, or the one its leading `get`, `set` or `new` implies.
    pub(crate) fn class(&self) -> Option<&'a str> {
        let keyword = match self.0.text("text").unwrap_or("").split_once(' ') {
            Some(("get", _)) => Some(Self::GET),
            Some(("set", _)) => Some(Self::SET),
            Some(("new", _)) => Some(Self::CONSTRUCTOR),
            _ => None,
        };
        self.0.text("kind").or(keyword)
    }

    /// Whether the signature is a getter or setter, which merge into one property.
    pub(crate) fn is_accessor(&self) -> bool {
        matches!(self.class(), Some(Self::GET | Self::SET))
    }

    /// The kind of symbol the signature becomes once accessors are merged out.
    pub(crate) fn role(&self) -> &'static str {
        match self.class() {
            Some("tsd-kind-enum-member") => "enum_case",
            Some(Self::CONSTRUCTOR) => "constructor",
            Some("tsd-kind-property") => "property",
            _ if self.sig().params.is_some() => "method",
            _ => "property",
        }
    }

    /// The default the description prints for the parameter `name`.
    pub(crate) fn default_of(&self, name: &str) -> Option<String> {
        let defaults = self.0.list("defaults").iter();
        let pairs = defaults.filter_map(|d| d.split_once(" = "));
        pairs
            .filter(|(n, _)| *n == name)
            .map(|(_, d)| d.to_string())
            .next()
    }

    /// The doc comment, labels and sources of the signature.
    pub(crate) fn doc(&self) -> Doc<'a> {
        Doc::new(self.0, Labels(self.0.list("labels")))
    }
}

/// One supertype list item, with the relation its list names.
#[derive(Clone, Copy)]
pub(crate) struct Super<'a>(pub(crate) &'static str, &'a Values);

impl<'a> Super<'a> {
    /// The supertype as written.
    pub(crate) fn text(&self) -> &'a str {
        self.1.text("text").unwrap_or("")
    }

    /// The page names the item's links point at: the file name before `.html`.
    pub(crate) fn targets(&self) -> impl Iterator<Item = &'a str> {
        let hrefs = self.1.list("targets").iter();
        hrefs.filter_map(|h| h.rsplit('/').next()?.strip_suffix(".html"))
    }
}

#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
