//! The Ruby model that every generator's reader fills: a class or module as a namespace, its
//! constants, its method and attribute blocks, and the parameters a heading lists. The readers of
//! YARD and RDoc both build these, and `convert` reads them into the snapshot.

use crate::base::html::spec::{Member, PageValues};
use crate::languages::ruby::doc::Doc;
use crate::languages::ruby::types::Types;
use crate::model::{Location, ParamKind};
use serde_json::{Value, json};

/// A class or module page: its heading and superclass, and the content it nests.
pub(crate) struct Namespace {
    /// `class` or `module`, as the heading names it.
    kind: &'static str,
    /// The name the heading gives, as written.
    name: String,
    /// The superclass the page names, for a class.
    superclass: Option<String>,
    /// The modules the sidebar lists as included, as written.
    includes: Vec<String>,
    /// The modules the sidebar lists as extended, as written.
    extends: Vec<String>,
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
            includes: page.own.list("includes").to_vec(),
            extends: page.own.list("extends").to_vec(),
            content: page.members.into_iter().next()?,
        })
    }

    /// The kind and name a heading such as `Class: Rich` gives. YARD titles the page of a class
    /// that inherits from an exception class `Exception: Name`, which is a class too. The name is
    /// one word; any other heading names no class or module.
    pub(crate) fn title(heading: &str) -> Option<(&'static str, String)> {
        let (kind, name) = [
            ("class", "Class: "),
            ("class", "Exception: "),
            ("module", "Module: "),
        ]
        .into_iter()
        .find_map(|(kind, prefix)| Some((kind, heading.strip_prefix(prefix)?.trim())))?;
        (!name.is_empty() && !name.contains(' ')).then(|| (kind, name.to_string()))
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
            None => match self.member_file() {
                Some(file) => (file, false),
                None => (self.derived_file(), true),
            },
        };
        (
            Location {
                linked: false,
                file,
                line: None,
            },
            derived,
        )
    }

    /// The file the namespace's own members name as their source, when the page names none: the
    /// member file the gem layout convention's file ends with, else the only file they all name.
    /// Members in several other files prove no single file, so the page gives none.
    fn member_file(&self) -> Option<String> {
        let mut files: Vec<&str> = self
            .blocks()
            .iter()
            .filter_map(|block| block.file())
            .map(|file| file.trim_start_matches("./"))
            .collect();
        files.sort_unstable();
        files.dedup();
        let derived = self.derived_file();
        let confirmed = files
            .iter()
            .find(|file| derived == **file || derived.ends_with(&format!("/{file}")));
        match (confirmed, files.as_slice()) {
            (Some(file), _) | (None, [file]) => Some((*file).to_string()),
            _ => None,
        }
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

    /// The modules listed under `label`, such as `Includes:` or `Extends:`: the names of a
    /// definition term in the page's content (YARD), then the ones a sidebar list gives (RDoc).
    pub(crate) fn mixins(&self, label: &str) -> Vec<&str> {
        let sidebar: &[String] = match label {
            "Includes:" => &self.includes,
            "Extends:" => &self.extends,
            _ => &[],
        };
        self.definition(label, "names")
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .chain(sidebar.iter().map(|name| name.trim()))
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
                entry
                    .values
                    .text("href")
                    .is_some_and(|href| Self::unescaped(href.trim_start_matches('#')) == anchor)
            })
    }

    /// The text with each `%XX` escape decoded: YARD escapes the anchor of a summary link, so
    /// `valid?` is linked as `valid%3F`, while the heading's own id keeps the question mark. A
    /// malformed escape is kept as written.
    fn unescaped(text: &str) -> String {
        let bytes = text.as_bytes();
        let hex = |at: usize| {
            let pair = std::str::from_utf8(bytes.get(at + 1..at + 3)?).ok()?;
            u8::from_str_radix(pair, 16).ok()
        };
        let mut decoded = Vec::with_capacity(bytes.len());
        let mut at = 0;
        while at < bytes.len() {
            match (bytes[at], hex(at)) {
                (b'%', Some(byte)) => {
                    decoded.push(byte);
                    at += 3;
                }
                (byte, _) => {
                    decoded.push(byte);
                    at += 1;
                }
            }
        }
        String::from_utf8_lossy(&decoded).into_owned()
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
        Some(Location {
            linked: false,
            file,
            line,
        })
    }

    /// The parameters the heading lists after the name.
    pub(crate) fn params(&self) -> Vec<Param> {
        let heading = self.field("heading").trim_start_matches(['#', '.']);
        Param::list(heading.strip_prefix(self.name()).unwrap_or(""))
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

/// A method parameter as a heading writes it: its name with any `*`, `**`, `&` prefix or
/// `:` suffix, and its default.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Param {
    /// The name as written.
    pub(crate) written: String,
    /// The default value as written.
    pub(crate) default: Option<String>,
}

impl Param {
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
#[path = "model.test.rs"]
mod tests;
