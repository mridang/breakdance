//! One rendered DocC page. The page spec names every element the reader takes: the eyebrow, title,
//! canonical URL, breadcrumb, platforms, badges, source link and prose of the whole page, the
//! tokens of the
//! declaration's code, and the relationship sections with their entries. `DocPage` and `Token` are
//! views that give those values their Swift meaning.

use crate::base::html::spec::{Field, Member, PageSpec, PageValues, Read, Record, Section};
use crate::base::html::{Child, Node, Page};
use crate::languages::swift::decl::Decl;
use crate::model::Location;
use serde_json::{Value, json};
use std::iter::once;

/// The page: the title block, the URL, breadcrumb, badges and prose, the declaration's code, and
/// the relationship sections with their entries. A page without an eyebrow, a title or a URL
/// documents nothing.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("eyebrow", ".topictitle .eyebrow", Read::Text),
        Field::within("title", ".topictitle h1.title", Read::Text),
        Field::within("url", "meta[property='og:url']", Read::Attr("content")),
        Field::within("ancestors", ".hierarchy-item a.parent", Read::Text).many(),
        Field::within("platforms", ".availability .platform", Read::Text).many(),
        Field::within("deprecated", ".current ~ .badge-deprecated", Read::Exists),
        Field::within("requirement", ".requirement-metadata strong", Read::Text),
        Field::within("source", "a.declaration-source-link", Read::Attr("href")),
        Field::within("abstract", ".abstract", Read::Text),
        Field::within(
            "paragraphs",
            ".primary-content .content p",
            Read::With(DocPage::paragraph),
        )
        .many(),
    ]),
    &[
        Section::new(
            "section.declaration pre.source code",
            "code",
            Record::new(&[
                Field::itself("kinds", Read::Each(Token::kinds)).many(),
                Field::itself("spellings", Read::Each(Token::spellings)).many(),
            ]),
        ),
        Section::new(
            ".contenttable-section",
            "relationships",
            Record::new(&[Field::within("title", "h3.contenttable-title", Read::Text)]),
        )
        .nested(&[Section::new(
            "li.relationships-item",
            "entry",
            Record::new(&[
                Field::within("href", "a", Read::Attr("href")),
                Field::itself("text", Read::Text),
            ]),
        )]),
    ],
)
.requiring(&["eyebrow", "title", "url"]);

/// One rendered page that documents a module or a symbol.
pub(crate) struct DocPage {
    /// The `swift.*` kind the eyebrow names, or `module`.
    kind: &'static str,
    /// The canonical path: the module, the containers, then the name kept whole.
    components: Vec<String>,
    /// The key of the canonical URL: the lowercase, decoded path below `documentation/`.
    url: String,
    /// The values the spec read, with the code and the relationship sections as members.
    values: PageValues,
}

impl DocPage {
    /// Reads one page, or none for a page that documents no symbol and no module (an API
    /// collection, an article).
    pub(crate) fn read(text: &str) -> Option<Self> {
        let values = PAGE.read(Node(Page::parse(text).root()))?;
        let own = &values.own;
        let url = Self::url_key(own.text("url")?)?;
        let ancestors = own.list("ancestors");
        let spellings = Self::code(&values).map_or(&[][..], |code| code.values.list("spellings"));
        let is_static = spellings.concat().split_whitespace().any(|w| w == "static");
        let kind = Self::kind_of(own.text("eyebrow")?, !ancestors.is_empty(), is_static)?;
        Some(Self {
            kind,
            components: Self::canonical(ancestors, own.text("title")?),
            url,
            values,
        })
    }

    /// The `swift.*` kind an eyebrow names, or none for a page that is not a symbol or a module.
    /// An operator is a free function outside any parent, and a method inside one: a type method
    /// when its declaration says `static`.
    fn kind_of(eyebrow: &str, nested: bool, is_static: bool) -> Option<&'static str> {
        Some(match eyebrow {
            "Framework" => "module",
            "Structure" => "swift.struct",
            "Class" | "Actor" => "swift.class",
            "Enumeration" => "swift.enum",
            "Protocol" => "swift.protocol",
            "Case" => "swift.enum.case",
            "Associated Type" => "swift.associatedtype",
            "Type Alias" => "swift.typealias",
            "Initializer" => "swift.init",
            "Instance Method" => "swift.method",
            "Type Method" => "swift.type.method",
            "Instance Property" => "swift.property",
            "Type Property" => "swift.type.property",
            "Instance Subscript" => "swift.subscript",
            "Type Subscript" => "swift.type.subscript",
            "Function" => "swift.func",
            "Operator" if !nested => "swift.func.op",
            "Operator" if is_static => "swift.type.method",
            "Operator" => "swift.method",
            "Global Variable" | "Variable" | "Constant" | "Global Constant" => "swift.var",
            "Macro" => "swift.macro",
            _ => return None,
        })
    }

    /// The canonical path of a page. A member's title carries its container (`Mode.fast`), so that
    /// prefix is dropped from the name; the breadcrumb is split at its dots, the name is not.
    fn canonical(ancestors: &[String], title: &str) -> Vec<String> {
        let containers = ancestors.get(1..).unwrap_or_default();
        let prefixes = [
            containers.join("."),
            containers.last().cloned().unwrap_or_default(),
        ];
        let name = prefixes
            .iter()
            .filter(|p| !p.is_empty())
            .find_map(|p| title.strip_prefix(&format!("{p}.")))
            .unwrap_or(title);
        ancestors
            .iter()
            .flat_map(|a| a.split('.'))
            .filter(|part| !part.is_empty())
            .map(String::from)
            .chain(once(name.to_string()))
            .collect()
    }

    /// The key of a URL or href: the lowercase, percent-decoded path below `documentation/`, or
    /// none when it does not point there.
    pub(crate) fn url_key(url: &str) -> Option<String> {
        let (_, tail) = url.split_once("/documentation/")?;
        let tail = tail.split(['?', '#']).next().unwrap_or(tail);
        let bytes = Self::decode(tail.trim_matches('/').as_bytes());
        Some(String::from_utf8_lossy(&bytes).to_lowercase())
    }

    /// The bytes with each `%XX` escape decoded. A malformed escape is kept as written.
    fn decode(bytes: &[u8]) -> Vec<u8> {
        let hex = |pair: &[u8]| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok();
        match bytes {
            [b'%', hi, lo, rest @ ..] => match hex(&[*hi, *lo]) {
                Some(byte) => once(byte).chain(Self::decode(rest)).collect(),
                None => once(b'%').chain(Self::decode(&bytes[1..])).collect(),
            },
            [first, rest @ ..] => once(*first).chain(Self::decode(rest)).collect(),
            [] => vec![],
        }
    }

    /// The text of a body paragraph, or none for one inside a list or an aside.
    fn paragraph(p: Node<'_>) -> Option<String> {
        let skipped = p
            .ancestors()
            .iter()
            .any(|a| matches!(a.tag(), "dl" | "aside"));
        (!skipped).then(|| p.text())
    }

    /// The first declaration code block of the page.
    fn code(values: &PageValues) -> Option<&Member> {
        values.of_kind("code").into_iter().next()
    }

    /// The `swift.*` kind, or `module`.
    pub(crate) fn kind(&self) -> &'static str {
        self.kind
    }

    /// Whether the page documents a module.
    pub(crate) fn is_module(&self) -> bool {
        self.kind == "module"
    }

    /// The canonical path, the module first.
    pub(crate) fn components(&self) -> &[String] {
        &self.components
    }

    /// The module the page belongs to: the first component of its path.
    pub(crate) fn module(&self) -> &str {
        &self.components[0]
    }

    /// The path below the module.
    pub(crate) fn path(&self) -> &[String] {
        &self.components[1..]
    }

    /// The `/`-separated key of the page, which stands in for a USR.
    pub(crate) fn key(&self) -> String {
        self.components.join("/")
    }

    /// The symbol's id: the module, then the dotted path below it.
    pub(crate) fn id(&self) -> String {
        format!("{}.{}", self.module(), self.path().join("."))
    }

    /// The key of the page's canonical URL, which links to the page match.
    pub(crate) fn url(&self) -> &str {
        &self.url
    }

    /// The declaration the page shows, as tokens.
    pub(crate) fn decl(&self) -> Decl<'_> {
        let list = |field| Self::code(&self.values).map_or(&[][..], |c| c.values.list(field));
        let tokens = list("kinds").iter().zip(list("spellings"));
        Decl::new(
            self.kind,
            tokens
                .map(|(kind, spelling)| Token { kind, spelling })
                .collect(),
        )
    }

    /// The relationship kind the requirement badge of a protocol member names.
    pub(crate) fn requirement(&self) -> Option<&'static str> {
        match self.values.own.text("requirement")? {
            "Required" => Some("requirementOf"),
            "Optional" => Some("optionalRequirementOf"),
            _ => None,
        }
    }

    /// Where the declaration's source link points: the file from the package's first `Sources`
    /// directory on, and the first number its fragment holds, if any. DocC writes the link only
    /// when the documentation is built with `--source-service`, as the base URL followed by the
    /// file's path in the checkout and `#L<line>`.
    pub(crate) fn location(&self) -> Option<Location> {
        let link = self.values.own.text("source")?;
        let (path, fragment) = link.split_once('#').unwrap_or((link, ""));
        let path = path.split('?').next().unwrap_or(path);
        let segments: Vec<&str> = path.split('/').collect();
        let sources = segments.iter().position(|s| *s == "Sources")?;
        let file = segments[sources..].join("/");
        let numbers = fragment.split(|c: char| !c.is_ascii_digit());
        let line = numbers
            .filter_map(|n| n.parse::<u32>().ok())
            .find(|line| *line > 0);
        file.ends_with(".swift").then_some(Location { file, line })
    }

    /// Whether the page shows the deprecation badge after its title.
    pub(crate) fn deprecated(&self) -> bool {
        self.values.own.flag("deprecated")
    }

    /// The `Conforms To` and `Inherits From` entries, in page order: the relationship kind, the
    /// URL key the entry links to, and the entry's text.
    pub(crate) fn supertypes(&self) -> Vec<(&'static str, Option<String>, &str)> {
        let sections = self.values.of_kind("relationships").into_iter();
        sections
            .filter_map(|section| match section.values.text("title")? {
                "Conforms To" => Some(("conformsTo", section)),
                "Inherits From" => Some(("inheritsFrom", section)),
                _ => None,
            })
            .flat_map(|(relation, section)| {
                section.children_of("entry").into_iter().map(move |entry| {
                    let link = entry.values.text("href").and_then(Self::url_key);
                    (relation, link, entry.values.text("text").unwrap_or(""))
                })
            })
            .collect()
    }

    /// The prose of the page, one paragraph per line: the abstract, then the body paragraphs.
    /// Empty ones are dropped, and none is left when there is no prose.
    pub(crate) fn docs(&self) -> Option<String> {
        let own = &self.values.own;
        let paragraphs = own.list("paragraphs").iter().map(String::as_str);
        let text = (own.text("abstract").into_iter().chain(paragraphs))
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        (!text.is_empty()).then_some(text)
    }

    /// The availability entries: each platform as `macOS 12.0+` lists it with its version, and an
    /// unconditional deprecation for every platform when the badge shows.
    pub(crate) fn availability(&self) -> Vec<Value> {
        let platforms = self.values.own.list("platforms").iter().filter_map(|text| {
            let (domain, rest) = text.split_once(' ')?;
            let digits = rest
                .split(|c: char| !c.is_ascii_digit() && c != '.')
                .next()?;
            let parts: Vec<Option<u64>> = digits.split('.').map(|p| p.parse().ok()).collect();
            let major = parts.first().copied().flatten()?;
            let minor = parts.get(1).copied().flatten().unwrap_or(0);
            Some(json!({"domain": domain, "introduced": {"major": major, "minor": minor}}))
        });
        let deprecation = json!({"domain": "*", "isUnconditionallyDeprecated": true});
        platforms
            .chain(self.deprecated().then_some(deprecation))
            .collect()
    }

    /// The symbol record of the page, as the symbol-graph format writes it.
    pub(crate) fn record(&self) -> Value {
        let decl = self.decl();
        let docs = self.docs().map(|docs| {
            let lines: Vec<Value> = docs.lines().map(|l| json!({"text": l})).collect();
            ("docComment", json!({"lines": lines}))
        });
        let entries = [
            Some(("kind", json!({"identifier": self.kind}))),
            Some((
                "identifier",
                json!({"precise": format!("html:{}", self.key())}),
            )),
            Some(("pathComponents", json!(self.path()))),
            Some(("accessLevel", json!("public"))),
            Some(("declarationFragments", json!(decl.fragments()))),
            Some(("availability", Value::Array(self.availability()))),
            decl.generics().map(|g| ("swiftGenerics", g)),
            docs,
        ];
        Value::Object(
            entries
                .into_iter()
                .flatten()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }
}

/// One token of a declaration: its class and its spelling.
#[derive(Clone, Copy)]
pub(crate) struct Token<'a> {
    /// The token class: `keyword`, `identifier`, `typeIdentifier`, `attribute`, `text`, ...
    pub(crate) kind: &'a str,
    /// The text of the token exactly as written.
    pub(crate) spelling: &'a str,
}

impl Token<'_> {
    /// The tokens under an element, as kinds and spellings. Text outside any token class is
    /// plain text, wrapping elements are walked through, and empty spellings are dropped.
    fn walk(node: Node<'_>) -> Vec<(&'static str, String)> {
        node.nodes()
            .into_iter()
            .flat_map(|child| match child {
                Child::Element(el) => match Self::class(el.attr("class").unwrap_or("")) {
                    Some(kind) => vec![(kind, el.raw_text())],
                    None => Self::walk(el),
                },
                Child::Text(text) => vec![("text", text.to_string())],
            })
            .filter(|(_, spelling)| !spelling.is_empty())
            .collect()
    }

    /// The kinds of the tokens under an element.
    fn kinds(node: Node<'_>) -> Vec<String> {
        Self::walk(node).into_iter().map(|t| t.0.into()).collect()
    }

    /// The spellings of the tokens under an element.
    fn spellings(node: Node<'_>) -> Vec<String> {
        Self::walk(node).into_iter().map(|t| t.1).collect()
    }

    /// The token kind of a DocC class list, or none for an element that is not a token. A class
    /// starting with `token-` that is not a known one is plain text.
    fn class(class: &str) -> Option<&'static str> {
        class
            .split_whitespace()
            .find_map(|c| match c {
                "token-keyword" => Some("keyword"),
                "token-identifier" => Some("identifier"),
                "token-externalParam" => Some("externalParam"),
                "token-internalParam" => Some("internalParam"),
                "token-genericParameter" => Some("genericParameter"),
                "token-attribute" => Some("attribute"),
                "type-identifier-link" | "token-typeIdentifier" => Some("typeIdentifier"),
                _ => None,
            })
            .or_else(|| class.contains("token-").then_some("text"))
    }

    /// The token as a declaration fragment of the symbol-graph format.
    pub(crate) fn json(self) -> Value {
        json!({"kind": self.kind, "spelling": self.spelling})
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
