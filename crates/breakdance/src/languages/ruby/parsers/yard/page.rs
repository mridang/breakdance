//! One YARD class or module page. The page spec names every element the reader takes: the title,
//! the heading and the superclass from the whole page, and under `#content` the overview
//! docstring and tags, the summary entries, the constants, the definition terms and the member
//! blocks, each block with its own docstring and tags. `Namespace`, `Constant` and `Block` are
//! views that give those values their Ruby meaning.

use crate::base::html::spec::{Field, Member, PageSpec, PageValues, Read, Record, Section};
use crate::base::html::{Node, Page};
use crate::languages::ruby::doc::{Doc, Docstring};
use crate::languages::ruby::types::Types;
use crate::model::{Location, ParamKind};
use serde_json::{Value, json};

/// A docstring: its text, with the notes it carries nested as tags.
const DOCSTRING: Section = Section::new(
    ".docstring",
    "docstring",
    Record::new(&[Field::itself("text", Read::With(Docstring::text))]),
)
.nested(&[
    Section::new(".note.deprecated", "deprecated", NOTE),
    Section::new(".note.private", "api", NOTE),
    Section::new(".note.notetag", "note", NOTE),
]);

/// A note of a docstring: the inline text it carries.
const NOTE: Record = Record::new(&[Field::within("text", ".inline", Read::Text)]);

/// A tag section list, with one nested tag per list item or example.
const TAGS: Section = Section::new(".tags", "tags", Record::new(&[])).nested(&[
    Section::new(".tags > ul.param > li", "param", ITEM),
    Section::new(".tags > ul.return > li", "return", ITEM),
    Section::new(".tags > ul.raise > li", "raise", ITEM),
    Section::new(".tags > ul.see > li", "see", SEE),
    Section::new(
        ".tags > .examples pre",
        "example",
        Record::new(&[Field::itself("text", Read::Raw)]),
    ),
]);

/// The name a tag item gives.
const NAME: Field = Field::within("name", ".name", Read::Text);

/// The types a tag item lists.
const TYPES: Field = Field::within("types", ".type tt", Read::Text).many();

/// A tag item: its name, its types and its inline description.
const ITEM: Record = Record::new(&[NAME, TYPES, Field::within("text", ".inline", Read::Text)]);

/// A see-also item: its name, its types and its whole text.
const SEE: Record = Record::new(&[NAME, TYPES, Field::itself("text", Read::Text)]);

/// The scope a YARD heading's anchor names: `-class_method` anchors a class member.
fn yard_scope(signature: Node<'_>) -> Option<String> {
    let class = signature.attr("id")?.ends_with("-class_method");
    Some(if class { "class" } else { "instance" }.into())
}

/// A method or attribute block: its heading's anchor, scope, name, text, extras and aliases, and
/// the source line that names its file.
const BLOCK: Record = Record::new(&[
    Field::within("anchor", ".signature", Read::Attr("id")),
    Field::within("scope", ".signature", Read::With(yard_scope)),
    Field::within("name", ".signature strong", Read::Text),
    Field::within("heading", ".signature", Read::Text).skipping(&[
        ".aliases",
        ".extras",
        ".note",
        ".deprecated",
    ]),
    Field::within("extras", ".signature span.extras", Read::Text),
    Field::within("aliases", ".signature .aliases span[id]", Read::Text).many(),
    Field::within("source", ".source_code .info.file", Read::Raw),
]);

/// The page: its title, heading and superclass, and the content with everything nested in it.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("version", "title", Read::Text),
        Field::within("heading", "#content h1", Read::Text).skipping(&[".note"]),
        Field::within("superclass", "#content .inheritName", Read::Text),
    ]),
    &[
        Section::new("#content", "content", Record::new(&[])).nested(&[
            DOCSTRING,
            TAGS,
            Section::new(
                "ul.summary > li",
                "summary",
                Record::new(&[
                    Field::within("href", "a", Read::Attr("href")),
                    Field::itself("classes", Read::Attr("class")),
                ]),
            )
            .requiring("href"),
            Section::new(
                "dl.constants > dt",
                "constant",
                Record::new(&[
                    Field::itself("id", Read::Attr("id")),
                    Field::within("docs", ".docstring", Read::With(Docstring::text)),
                    Field::beside("dd", "dd", Read::Exists),
                    Field::beside("value", "dd", Read::With(Constant::value)),
                ]),
            ),
            Section::new(
                "dt",
                "definition",
                Record::new(&[
                    Field::itself("term", Read::Text),
                    Field::beside("names", "dd", Read::With(Namespace::names)),
                    Field::beside("line", "dd", Read::With(Namespace::first_line)),
                ]),
            ),
            Section::new("[id$=attr_details] > .method_details", "attribute", BLOCK)
                .requiring("name")
                .nested(&[DOCSTRING, TAGS]),
            Section::new(".method_details", "method", BLOCK)
                .requiring("name")
                .nested(&[DOCSTRING, TAGS]),
        ]),
    ],
);

/// One YARD page as read: the YARD version its title names, and the class or module it
/// documents, if it documents one.
pub(crate) struct YardPage {
    /// The YARD version, the word after `YARD ` in the title.
    pub(crate) version: Option<String>,
    /// The class or module the page documents.
    pub(crate) namespace: Option<Namespace>,
}

impl YardPage {
    /// Reads one page of `yard doc` output.
    pub(crate) fn read(text: &str) -> Self {
        let html = Page::parse(text);
        let values = PAGE.read(Node(html.root()));
        let version = values
            .as_ref()
            .and_then(|page| page.own.text("version"))
            .and_then(|title| title.split("YARD ").nth(1))
            .and_then(|rest| rest.split_whitespace().next())
            .map(String::from);
        Self {
            version,
            namespace: values.and_then(Namespace::of),
        }
    }
}

/// A class or module page: its heading and superclass, and the content it nests.
pub(crate) struct Namespace {
    /// `class` or `module`, as the heading names it.
    kind: &'static str,
    /// The name the heading gives, as written.
    name: String,
    /// The superclass the page names, for a class.
    superclass: Option<String>,
    /// The content element, with its docstring, tags, summary, constants, terms and blocks.
    content: Member,
}

impl Namespace {
    /// The namespace a page documents, or none when its heading names no class or module.
    pub(crate) fn of(page: PageValues) -> Option<Self> {
        let (kind, name) = Self::title(page.own.text("heading")?)?;
        let superclass = page.own.text("superclass").filter(|_| kind == "class");
        Some(Self {
            kind,
            name,
            superclass: superclass.map(String::from),
            content: page.members.into_iter().next()?,
        })
    }

    /// The kind and name a heading such as `Class: Rich` gives. The name is one word; any other
    /// heading names no class or module.
    pub(crate) fn title(heading: &str) -> Option<(&'static str, String)> {
        let (kind, name) = [("class", "Class: "), ("module", "Module: ")]
            .into_iter()
            .find_map(|(kind, prefix)| Some((kind, heading.strip_prefix(prefix)?.trim())))?;
        (!name.is_empty() && !name.contains(' ')).then(|| (kind, name.to_string()))
    }

    /// The names a definition value lists, joined by commas: its object links, else its text.
    fn names(dd: Node<'_>) -> Option<String> {
        let links: Vec<String> = dd.all(".object_link").iter().map(|a| a.text()).collect();
        Some(if links.is_empty() {
            dd.text()
        } else {
            links.join(",")
        })
    }

    /// The first non-empty line of a definition value, each run of text split on its own.
    fn first_line(dd: Node<'_>) -> Option<String> {
        dd.0.text()
            .flat_map(str::lines)
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(String::from)
    }

    /// `class` or `module`.
    pub(crate) fn kind(&self) -> &'static str {
        self.kind
    }

    /// The namespace's id: its name without a leading `::`.
    pub(crate) fn id(&self) -> &str {
        Types::unrooted(&self.name)
    }

    /// The overview docstring and the tags of the page.
    pub(crate) fn doc(&self) -> Doc<'_> {
        Doc::of(&self.content)
    }

    /// The superclass a class page names.
    pub(crate) fn superclass(&self) -> Option<&str> {
        self.superclass.as_deref()
    }

    /// The file the namespace is defined in.
    pub(crate) fn file(&self) -> Option<&str> {
        self.definition("Defined in:", "line")
    }

    /// Where the namespace is defined, and whether that is derived rather than named: the first
    /// file `Defined in:` names, else the file its name gives by the gem layout convention.
    /// YARD names no line for a namespace, so it has none.
    pub(crate) fn location(&self) -> (Location, bool) {
        let named = self
            .file()
            .map(|file| file.trim_end_matches(',').trim_start_matches("./"))
            .filter(|file| !file.is_empty());
        let (file, derived) = match named {
            Some(file) => (file.to_string(), false),
            None => (self.derived_file(), true),
        };
        (Location { file, line: None }, derived)
    }

    /// The file the gem layout convention gives the namespace: each segment of its name in snake
    /// case, as a path under `lib/`. `Outer::HTTPClient` gives `lib/outer/http_client.rb`.
    pub(crate) fn derived_file(&self) -> String {
        let segments: Vec<String> = self.id().split("::").map(Self::snake).collect();
        format!("lib/{}.rb", segments.join("/"))
    }

    /// A constant name in snake case: a word break before a capital that follows a lowercase
    /// letter or a digit, or that starts a word after a run of capitals.
    fn snake(name: &str) -> String {
        let chars: Vec<char> = name.chars().collect();
        chars
            .iter()
            .enumerate()
            .flat_map(|(at, c)| {
                let before = at.checked_sub(1).map(|i| chars[i]);
                let after = chars.get(at + 1);
                let breaks = c.is_uppercase()
                    && before.is_some_and(|b| {
                        b.is_lowercase()
                            || b.is_ascii_digit()
                            || (b.is_uppercase() && after.is_some_and(|a| a.is_lowercase()))
                    });
                breaks.then_some('_').into_iter().chain(c.to_lowercase())
            })
            .collect()
    }

    /// The modules listed under `label`, such as `Includes:` or `Extends:`.
    pub(crate) fn mixins(&self, label: &str) -> Vec<&str> {
        self.definition(label, "names")
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .collect()
    }

    /// The `field` of the first definition term named `label` that has one.
    fn definition(&self, label: &str, field: &str) -> Option<&str> {
        self.content
            .children_of("definition")
            .into_iter()
            .filter(|term| term.values.text("term") == Some(label))
            .find_map(|term| term.values.text(field))
    }

    /// The constants of the page: each `dt` whose id names a constant and that a `dd` follows.
    pub(crate) fn constants(&self) -> Vec<Constant<'_>> {
        self.content
            .children_of("constant")
            .into_iter()
            .filter(|term| term.values.flag("dd"))
            .filter_map(|term| {
                Some(Constant {
                    name: term.values.text("id")?.strip_suffix("-constant")?,
                    docs: term.values.text("docs"),
                    value: term.values.text("value"),
                })
            })
            .collect()
    }

    /// The method and attribute blocks of the page, in document order.
    pub(crate) fn blocks(&self) -> Vec<Block<'_>> {
        self.content
            .children
            .iter()
            .filter(|member| matches!(member.kind, "attribute" | "method"))
            .map(|member| Block { page: self, member })
            .collect()
    }

    /// The last summary entry that links to the anchor.
    fn summary(&self, anchor: &str) -> Option<&Member> {
        self.content
            .children_of("summary")
            .into_iter()
            .rfind(|entry| {
                entry.values.text("href").map(|h| h.trim_start_matches('#')) == Some(anchor)
            })
    }
}

/// A constant: its name, its docstring and its value as written.
#[derive(Clone, Copy)]
pub(crate) struct Constant<'a> {
    /// The constant's name.
    pub(crate) name: &'a str,
    /// The docstring its term carries.
    pub(crate) docs: Option<&'a str>,
    /// The value the definition shows.
    pub(crate) value: Option<&'a str>,
}

impl Constant<'_> {
    /// The value a constant's `dd` shows in its code block.
    fn value(dd: Node<'_>) -> Option<String> {
        dd.first("pre").map(|pre| pre.text())
    }
}

/// A method or attribute block of a page, read with the summary entry that lists it.
#[derive(Clone, Copy)]
pub(crate) struct Block<'a> {
    /// The page the block is on.
    page: &'a Namespace,
    /// The block's values, with its docstring and tags nested.
    member: &'a Member,
}

impl<'a> Block<'a> {
    /// The text of one of the block's fields, empty when it has none.
    fn field(&self, name: &str) -> &'a str {
        self.member.values.text(name).unwrap_or("")
    }

    /// The name the heading gives.
    pub(crate) fn name(&self) -> &'a str {
        self.field("name")
    }

    /// The attribute's name, without a writer's `=`.
    pub(crate) fn base(&self) -> &'a str {
        self.name().trim_end_matches('=')
    }

    /// The id of the namespace the block is on.
    pub(crate) fn owner(&self) -> &'a str {
        self.page.id()
    }

    /// True for a block of an attribute's details.
    pub(crate) fn is_attribute(&self) -> bool {
        self.member.kind == "attribute"
    }

    /// True for a member of the class itself, which the page's scope names.
    pub(crate) fn is_class(&self) -> bool {
        self.field("scope") == "class"
    }

    /// `class` or `instance`.
    pub(crate) fn scope(&self) -> &'static str {
        if self.is_class() { "class" } else { "instance" }
    }

    /// The id of `name` under the block's namespace: `.` joins a class member, `#` the others.
    pub(crate) fn id(&self, name: &str) -> String {
        format!("{}{}", self.owner(), self.joined(name))
    }

    /// The YARD path of `name`, under the namespace's name as written.
    pub(crate) fn path(&self, name: &str) -> String {
        format!("{}{}", self.page.name, self.joined(name))
    }

    /// The name with the separator a member of this scope takes.
    fn joined(&self, name: &str) -> String {
        format!("{}{name}", if self.is_class() { "." } else { "#" })
    }

    /// The names the heading lists as aliases.
    pub(crate) fn aliases(&self) -> &'a [String] {
        self.member.values.list("aliases")
    }

    /// True when the heading's extras carry the word, such as `readonly` or `private`.
    fn has(&self, word: &str) -> bool {
        self.field("extras")
            .split(|c: char| !c.is_alphanumeric())
            .any(|x| x == word)
    }

    /// The classes of the summary entry that lists the block.
    fn listed(&self) -> Vec<&'a str> {
        self.page
            .summary(self.field("anchor"))
            .and_then(|entry| entry.values.text("classes"))
            .map(|classes| classes.split_whitespace().collect())
            .unwrap_or_default()
    }

    /// The visibility word the summary entry gives, else the one the heading's extras carry.
    pub(crate) fn visibility(&self) -> Option<&'static str> {
        let listed = self.listed();
        ["public", "protected", "private"]
            .into_iter()
            .find(|word| listed.contains(word))
            .or_else(|| {
                ["public", "protected", "private"]
                    .into_iter()
                    .find(|w| self.has(w))
            })
    }

    /// True when the summary entry marks the block deprecated.
    pub(crate) fn listed_deprecated(&self) -> bool {
        self.listed().contains(&"deprecated")
    }

    /// The block's docstring and tags.
    pub(crate) fn doc(&self) -> Doc<'a> {
        Doc::of(self.member)
    }

    /// The file the source table names, as `File 'x.rb', line 12` writes it.
    pub(crate) fn file(&self) -> Option<&'a str> {
        let (_, rest) = self.field("source").split_once("File '")?;
        rest.split_once('\'').map(|(file, _)| file)
    }

    /// The line the source table names.
    pub(crate) fn line(&self) -> Option<u64> {
        let (_, number) = self.field("source").rsplit_once("line ")?;
        number.trim().parse().ok()
    }

    /// Where the source table says the block is defined: its file, and its line when it names one.
    pub(crate) fn location(&self) -> Option<Location> {
        let file = self.file()?.trim_start_matches("./").to_string();
        let line = self.line().and_then(|line| u32::try_from(line).ok());
        Some(Location { file, line })
    }

    /// The parameters the heading lists after the name.
    pub(crate) fn params(&self) -> Vec<YardParam> {
        let heading = self.field("heading").trim_start_matches(['#', '.']);
        YardParam::list(heading.strip_prefix(self.name()).unwrap_or(""))
    }

    /// The accessors an attribute block makes, each as this block and its method name: the
    /// reader unless it is a writer or write-only, then the writer unless it is read-only.
    pub(crate) fn accessors(&self) -> Vec<(Self, String)> {
        let writer = self.name().ends_with('=');
        [
            (!writer && !self.has("writeonly"), self.base().to_string()),
            (writer || !self.has("readonly"), format!("{}=", self.base())),
        ]
        .into_iter()
        .filter(|(made, _)| *made)
        .map(|(_, name)| (*self, name))
        .collect()
    }
}

/// A method parameter as a YARD heading writes it: its name with any `*`, `**`, `&` prefix or
/// `:` suffix, and its default.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct YardParam {
    /// The name as written.
    pub(crate) written: String,
    /// The default value as written.
    pub(crate) default: Option<String>,
}

impl YardParam {
    /// The parameters of the text after a method's name: `(a, b = 1)` gives `a`, then `b` with
    /// its default. Text with no closed parameter list gives none.
    pub(crate) fn list(rest: &str) -> Vec<Self> {
        let rest = rest.trim_start();
        match rest
            .starts_with('(')
            .then(|| Types::BRACKETS.matching_close(rest, 0))
            .flatten()
        {
            Some(close) => Types::split(&rest[1..close], ',')
                .iter()
                .map(|text| Self::parse(text))
                .collect(),
            None => vec![],
        }
    }

    /// One parameter: `*rest`, `**opts` and `&blk` keep their prefix, `times: 3` is a keyword
    /// with its default, and `loud = false` is a positional with its default.
    fn parse(text: &str) -> Self {
        let word = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_');
        let split = |sep: char| {
            text.split_once(sep)
                .map(|(left, right)| (left.trim(), right.trim()))
                .filter(|(left, _)| !text.starts_with(['&', '*']) && word(left))
        };
        match (split('='), split(':')) {
            (Some((name, default)), _) => Self::new(name, Some(default)),
            (None, Some((name, default))) => {
                Self::new(&format!("{name}:"), Some(default).filter(|d| !d.is_empty()))
            }
            _ => Self::new(text, None),
        }
    }

    /// A parameter with the given name and default.
    fn new(written: &str, default: Option<&str>) -> Self {
        Self {
            written: written.to_string(),
            default: default.map(String::from),
        }
    }

    /// The kind the name marks and the name without its mark: `&` a block, `**` a keyword
    /// catch-all, `*` a catch-all, a trailing `:` a keyword, and anything else a positional.
    fn marked(&self) -> (ParamKind, &str) {
        let n = self.written.as_str();
        let prefixes = [
            ("&", ParamKind::Block),
            ("**", ParamKind::KeywordVariadic),
            ("*", ParamKind::Variadic),
        ];
        prefixes
            .into_iter()
            .find_map(|(mark, kind)| Some((kind, n.strip_prefix(mark)?)))
            .or_else(|| Some((ParamKind::KeywordOnly, n.strip_suffix(':')?)))
            .unwrap_or((ParamKind::Positional, n))
    }

    /// The kind the name marks.
    pub(crate) fn kind(&self) -> ParamKind {
        self.marked().0
    }

    /// The name without its prefix or `:` suffix.
    pub(crate) fn name(&self) -> &str {
        self.marked().1
    }

    /// The parameter as the `params` entry of a symbol's ext writes it.
    pub(crate) fn json(&self) -> Value {
        json!({"name": self.written, "default": self.default})
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
