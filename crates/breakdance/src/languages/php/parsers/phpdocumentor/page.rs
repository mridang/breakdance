//! One phpDocumentor HTML page. The page spec names every element the reader takes: the heading
//! links, the first `found in` aside and the first summary of the whole page, then each `article`
//! (a class, a member, a function or the file) with its signature and arguments nested, and the
//! `div` labels. `Page`, `Article` and `Argument` are views that give those values their PHP
//! meaning.

use crate::base::html::spec::{Field, Member, PageSpec, PageValues, Read, Record, Section};
use crate::base::html::{Child, Node, Page as Html};
use anyhow::{Result, anyhow};

/// The type of a property, a constant or an argument, read from its signature fragment.
const TYPE: Read = Read::With(Article::type_text);

/// A signature: its name, the text before the name, its types and its default, with each
/// argument nested.
const SIGNATURE: Section = Section::new(
    "code.phpdocumentor-signature",
    "signature",
    Record::new(&[
        Field::within("name", ".phpdocumentor-signature__name", Read::Text),
        Field::itself("head", Read::With(Article::head)),
        Field::within("returns", ".phpdocumentor-signature__response_type", TYPE),
        Field::within("type", ".phpdocumentor-signature__type", TYPE),
        Field::within(
            "default",
            ".phpdocumentor-signature__default-value",
            Read::Text,
        ),
    ]),
)
.nested(&[Section::new(
    ".phpdocumentor-signature__argument",
    "argument",
    Record::new(&[
        Field::itself("text", Read::Text),
        Field::itself("raw", Read::Raw),
        Field::within(
            "name",
            ".phpdocumentor-signature__argument__name",
            Read::Text,
        ),
        Field::within(
            "type",
            ".phpdocumentor-signature__argument__type, .phpdocumentor-signature__argument__return-type",
            TYPE,
        ),
    ]),
)]);

/// The `found in` aside of a page or an article.
const FOUND_IN: &str = "aside.phpdocumentor-element-found-in";

/// The summary of a page or an article.
const SUMMARY: &str = "p.phpdocumentor-summary";

/// The page: the stems its heading links name, the file and summary it shows first, and every
/// article and label in document order.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("stems", "a.headerlink", Read::With(Page::stem)).many(),
        Field::within("file", FOUND_IN, Read::With(Article::file)),
        Field::within("line", FOUND_IN, Read::With(Article::found_line)),
        Field::within("summary", SUMMARY, Read::Text),
    ]),
    &[
        Section::new(
            "article",
            "article",
            Record::new(&[
                Field::itself("class", Read::Attr("class")),
                Field::within("heading", ".phpdocumentor-element__name", Read::Text),
                Field::within("summary", SUMMARY, Read::Text),
                Field::within("file", FOUND_IN, Read::With(Article::file)),
                Field::within("line", FOUND_IN, Read::With(Article::found_line)),
                Field::within("labels", ".phpdocumentor-label", Read::Text).many(),
                Field::within("link", "a.headerlink", Read::Attr("href")),
                Field::within("tags", ".phpdocumentor-tag__name", Read::Text).many(),
                Field::within("modifiers", ".phpdocumentor-element__modifier", Read::Text).many(),
                Field::within("backing", ".phpdocumentor-element__extends", Read::Text),
                Field::within(
                    "extends",
                    ".phpdocumentor-element__extends",
                    Read::Each(Article::link_names),
                )
                .many(),
                Field::within(
                    "implements",
                    ".phpdocumentor-element__implements",
                    Read::Each(Article::link_names),
                )
                .many(),
            ]),
        )
        .nested(&[SIGNATURE]),
        Section::new(
            "dt.phpdocumentor-table-of-contents__entry.-case",
            "case",
            Record::new(&[
                Field::within("name", "a", Read::Text),
                Field::within("value", "span", Read::Text),
            ]),
        ),
        Section::new(
            "div.phpdocumentor-label",
            "label",
            Record::new(&[Field::itself("text", Read::Text)]),
        ),
    ],
);

/// One page as read: a class page, a file page, or neither.
pub(crate) struct Page {
    /// The page's own values and its articles and labels in document order.
    values: PageValues,
}

impl Page {
    /// Reads one page of `phpdoc -t out` output.
    pub(crate) fn read(text: &str) -> Self {
        let html = Html::parse(text);
        let values = PAGE.read(Node(html.root()));
        Self {
            values: values.expect("the page spec accepts any page"),
        }
    }

    /// Whether the page describes code: it has a class, a file or a function article. The index
    /// pages (the landing page, graphs, indices, namespaces, packages and reports) do not.
    pub(crate) fn describes_code(&self) -> bool {
        let file = self.articles().iter().any(|a| a.has("-file"));
        self.kind().is_some() || file || !self.functions().is_empty()
    }

    /// Checks a page that describes code, numbered from 1: a class page names its class and each
    /// member, and any other page is a file page whose functions are named.
    pub(crate) fn check(&self, number: usize) -> Result<()> {
        let unnamed = |articles: Vec<Article<'_>>| articles.iter().any(|a| a.name().is_none());
        let fault = match self.kind() {
            Some(_) if self.name().is_none() => {
                Some("no classes/<Ns-Cls>.html heading anchor names the class")
            }
            Some(_) if unnamed(self.members()) => Some("member without a name"),
            None if unnamed(self.functions()) => Some("function without a name"),
            _ => None,
        };
        match fault {
            Some(fault) => Err(anyhow!(fault).context(format!("php HTML page {number}"))),
            None => Ok(()),
        }
    }

    /// The `Ns-Cls` stem of a `classes/<Ns-Cls>.html` heading link, when it has one.
    fn stem(link: Node<'_>) -> Option<String> {
        let path = link.attr("href")?.strip_prefix("classes/")?;
        let stem = path.split('.').next()?;
        (!stem.is_empty()).then(|| stem.to_string())
    }

    /// The articles of the page, in document order.
    pub(crate) fn articles(&self) -> Vec<Article<'_>> {
        let articles = self.values.of_kind("article").into_iter();
        let views = articles.map(|member| Article { page: self, member });
        views.collect()
    }

    /// The class-like kind of the page: the first class, interface, trait or enum article's.
    /// phpDocumentor marks an enum's article `-class`, so a `-class` page that lists enum cases or
    /// shows a backing type after its name is an enum.
    pub(crate) fn kind(&self) -> Option<&'static str> {
        let kind = self.articles().iter().find_map(Article::class_kind);
        let cases = self.articles().iter().any(|a| a.has("-enum-case"));
        match kind {
            Some("class") if cases || self.backing_type().is_some() => Some("enum"),
            other => other,
        }
    }

    /// The fully qualified name of the class, from its first `classes/` heading link. PHP names
    /// never hold a `-`, so the dashed stem maps back to `Ns\Cls`.
    pub(crate) fn name(&self) -> Option<String> {
        let stem = self.values.own.list("stems").first();
        stem.map(|stem| stem.replace('-', "\\"))
    }

    /// The supertypes a class-like page's header lists, each with its relation word: `extends`
    /// for a parent class or interface, `implements` for an interface. Read from the first
    /// class-like article, which heads the page.
    pub(crate) fn supertypes(&self) -> Vec<(&'static str, String)> {
        let head = self
            .articles()
            .into_iter()
            .find(|a| a.class_kind().is_some());
        let names = |relation: &'static str| {
            let listed = head.iter().flat_map(|a| a.member.values.list(relation));
            listed
                .map(move |name| (relation, name.to_string()))
                .collect::<Vec<_>>()
        };
        [names("extends"), names("implements")].concat()
    }

    /// The file the page names in its first `found in` aside.
    pub(crate) fn file(&self) -> Option<&str> {
        self.values.own.text("file")
    }

    /// The line of the page's `found in` aside.
    pub(crate) fn line(&self) -> Option<u64> {
        self.values.own.text("line")?.parse().ok()
    }

    /// The summary the page shows first, when it is not empty.
    pub(crate) fn summary(&self) -> Option<&str> {
        self.values.own.text("summary").filter(|s| !s.is_empty())
    }

    /// Whether a label before the first member article reads `<word> yes`, such as `Abstract`.
    pub(crate) fn labelled(&self, word: &str) -> bool {
        let member = |m: &Member| {
            Article {
                page: self,
                member: m,
            }
            .member_kind()
            .is_some()
        };
        let leading = self.values.members.iter();
        let leading = leading.take_while(|m| m.kind != "article" || !member(m));
        leading.filter(|m| m.kind == "label").any(|label| {
            let text = label.values.text("text").unwrap_or("").replace(' ', "");
            text.to_lowercase().contains(&format!("{word}yes"))
        })
    }

    /// The member articles of a class page: its constants, then its properties, then its
    /// methods, each in document order.
    pub(crate) fn members(&self) -> Vec<Article<'_>> {
        let articles = self.articles();
        ["constant", "property", "method"]
            .into_iter()
            .flat_map(|kind| {
                articles
                    .iter()
                    .filter(move |a| a.member_kind() == Some(kind))
            })
            .copied()
            .collect()
    }

    /// The namespace-level constant articles of a file page, in document order.
    pub(crate) fn constants(&self) -> Vec<Article<'_>> {
        let articles = self.articles().into_iter();
        let file_page = self.kind().is_none();
        articles
            .filter(|a| file_page && a.has("-constant"))
            .collect()
    }

    /// The value the table of contents of an enum page shows for the case, such as `'K'`.
    pub(crate) fn case_value(&self, name: &str) -> Option<&str> {
        let cases = self.values.members.iter().filter(|m| m.kind == "case");
        let mut cases = cases.filter(|m| m.values.text("name") == Some(name));
        let shown = cases.find_map(|m| m.values.text("value"))?;
        let value = shown.trim_start_matches(|c: char| c == '=' || c.is_whitespace());
        Some(value.trim()).filter(|v| !v.is_empty())
    }

    /// The backing type a page's header shows after the enum name, such as `string`.
    pub(crate) fn backing_type(&self) -> Option<&str> {
        let head = self
            .articles()
            .into_iter()
            .find(|a| a.class_kind().is_some())?;
        head.member
            .values
            .text("backing")
            .and_then(|t| t.trim().strip_prefix(':'))
            .map(str::trim)
            .filter(|t| !t.is_empty())
    }

    /// The function articles of a file page, in document order.
    pub(crate) fn functions(&self) -> Vec<Article<'_>> {
        let articles = self.articles().into_iter();
        articles.filter(|a| a.has("-function")).collect()
    }
}

/// An article of a page: a class, a member, a function or the file.
#[derive(Clone, Copy)]
pub(crate) struct Article<'a> {
    /// The page the article is on.
    page: &'a Page,
    /// The article's values, with its signature nested.
    member: &'a Member,
}

impl<'a> Article<'a> {
    /// The text a signature fragment shows as a type: each `<abbr>` with a title gives the title,
    /// whitespace is dropped, and the leading `\` of each union member is removed.
    fn type_text(node: Node<'_>) -> Option<String> {
        let compact = Self::shown(node).replace(char::is_whitespace, "");
        let (marker, rest) = compact.split_at(usize::from(compact.starts_with('?')));
        let members: Vec<&str> = rest
            .split('|')
            .map(|p| p.trim_start_matches('\\'))
            .collect();
        Some(format!("{marker}{}", members.join("|")))
    }

    /// The text under a fragment, with each titled `<abbr>` read as its title.
    fn shown(node: Node<'_>) -> String {
        let parts = node.nodes().into_iter().map(|child| match child {
            Child::Text(text) => text.to_string(),
            Child::Element(el) => match el.attr("title").filter(|_| el.tag() == "abbr") {
                Some(title) => title.to_string(),
                None => Self::shown(el),
            },
        });
        parts.collect()
    }

    /// The text of a signature before its name element, or all of it without one.
    fn head(sig: Node<'_>) -> Option<String> {
        let name = sig
            .first(".phpdocumentor-signature__name")
            .map(|n| n.0.id());
        let before = sig
            .0
            .descendants()
            .take_while(|node| Some(node.id()) != name);
        let texts = before.filter_map(|node| node.value().as_text().map(|t| t.to_string()));
        Some(texts.collect())
    }

    /// The file path a `found in` aside's file link holds in its title.
    fn file(aside: Node<'_>) -> Option<String> {
        let link = aside.first(".phpdocumentor-element-found-in__file")?;
        link.attr("title").map(String::from)
    }

    /// The line a `found in` aside shows.
    fn found_line(aside: Node<'_>) -> Option<String> {
        let line = aside.first(".phpdocumentor-element-found-in__line")?;
        Some(line.text())
    }

    /// One of the article's fields.
    fn field(&self, name: &str) -> Option<&'a str> {
        self.member.values.text(name)
    }

    /// Whether the article's class attribute holds the token, such as `-method`.
    pub(crate) fn has(&self, token: &str) -> bool {
        let class = self.field("class").unwrap_or("");
        class.split_whitespace().any(|c| c == token)
    }

    /// The first of the words whose `-<word>` token the article holds.
    fn token(&self, words: &[&'static str]) -> Option<&'static str> {
        let held = |word: &&&str| self.has(&format!("-{word}"));
        words.iter().find(held).copied()
    }

    /// `class`, `interface`, `trait` or `enum` for a class-like article.
    fn class_kind(&self) -> Option<&'static str> {
        self.token(&["class", "interface", "trait", "enum"])
    }

    /// The names a class header's `extends` or `implements` links title, fully qualified and
    /// without the leading backslash the title holds.
    fn link_names(node: Node<'_>) -> Vec<String> {
        let titles = node
            .all("abbr")
            .into_iter()
            .filter_map(|abbr| abbr.attr("title"));
        titles
            .map(|title| title.trim_start_matches('\\').to_string())
            .collect()
    }

    /// `method`, `property` or `constant` for a member article. An enum case is a constant.
    pub(crate) fn member_kind(&self) -> Option<&'static str> {
        match self.token(&["method", "property", "constant", "enum-case"]) {
            Some("enum-case") => Some("constant"),
            kind => kind,
        }
    }

    /// The visibility its token gives, `public` without one.
    pub(crate) fn visibility(&self) -> &'static str {
        let shown = self.token(&["public", "protected", "private"]);
        shown.unwrap_or("public")
    }

    /// Whether the article is deprecated: by a label, or, for a member of a class page, by its
    /// bare `deprecated` token.
    pub(crate) fn deprecated(&self) -> bool {
        let labels = self.member.values.list("labels").iter();
        let labelled = labels
            .map(|l| l.to_lowercase())
            .any(|l| l.contains("deprecated"));
        labelled || self.owner().is_some() && self.has("deprecated")
    }

    /// Whether the article is a method of an interface page.
    pub(crate) fn in_interface(&self) -> bool {
        self.page.kind() == Some("interface") && self.owner().is_some()
    }

    /// The article's summary, when it is not empty.
    pub(crate) fn summary(&self) -> Option<&'a str> {
        self.field("summary").filter(|s| !s.is_empty())
    }

    /// The value the table of contents of the page shows for this enum case.
    pub(crate) fn case_value(&self) -> Option<&'a str> {
        let case = self.has("-enum-case");
        self.name()
            .filter(|_| case)
            .and_then(|name| self.page.case_value(name))
    }

    /// The line the article's `found in` aside gives.
    pub(crate) fn line(&self) -> Option<u64> {
        self.field("line")?.parse().ok()
    }

    /// The file the article names, or else the file of its page.
    pub(crate) fn found_file(&self) -> Option<&'a str> {
        self.field("file").or_else(|| self.page.file())
    }

    /// One field of the article's signature.
    pub(crate) fn signature(&self, name: &str) -> Option<&'a str> {
        let signature = self.member.children_of("signature").into_iter().next()?;
        signature.values.text(name)
    }

    /// The name of the declaration: its signature's name, or else its heading.
    pub(crate) fn name(&self) -> Option<&'a str> {
        self.signature("name").or_else(|| self.field("heading"))
    }

    /// Whether the signature shows the word before the name, such as `static`.
    /// Whether the heading shows a modifier with this text, such as `read-only` on a property.
    pub(crate) fn has_modifier(&self, text: &str) -> bool {
        self.member
            .values
            .list("modifiers")
            .iter()
            .any(|m| m == text)
    }

    /// Whether the article's docblock has a tag with this name, such as `no-named-arguments`.
    pub(crate) fn has_tag(&self, name: &str) -> bool {
        self.member
            .values
            .list("tags")
            .iter()
            .any(|tag| tag == name)
    }

    /// Whether the signature shows a reference operator before the name, so the callable returns
    /// by reference: `function &name()` or `static function &name()`.
    pub(crate) fn returns_by_ref(&self) -> bool {
        self.signature("head").unwrap_or("").contains('&')
    }

    /// Whether the signature has the word, as its own whitespace-separated token.
    pub(crate) fn has_word(&self, word: &str) -> bool {
        let head = self.signature("head").unwrap_or("");
        head.split_whitespace().any(|w| w == word)
    }

    /// The return type the signature shows, none for a constructor or for a function's `mixed`,
    /// which phpDocumentor prints when none is declared.
    pub(crate) fn returns(&self) -> Option<&'a str> {
        let shown = self.signature("returns");
        match self.owner() {
            Some(_) => shown.filter(|_| self.name() != Some("__construct")),
            None => shown.filter(|ty| *ty != "mixed"),
        }
    }

    /// The arguments of the signature, in order.
    pub(crate) fn arguments(&self) -> Vec<Argument<'a>> {
        let signature = self.member.children_of("signature").into_iter().next();
        let arguments = signature
            .map(|s| s.children_of("argument"))
            .unwrap_or_default();
        let numbered = arguments.into_iter().enumerate();
        numbered
            .map(|(at, member)| Argument { at, member })
            .collect()
    }

    /// The class the member belongs to, for a member of a class page.
    pub(crate) fn owner(&self) -> Option<String> {
        self.page.kind().and(self.page.name())
    }

    /// The name of a member, or a function's name with its namespace, from its heading link
    /// `namespaces/<slug>.html#...`: the slug `default` is the global namespace, and any other
    /// slug is the namespace with `-` for `\`.
    pub(crate) fn qualified(&self) -> Option<String> {
        let short = self.name()?;
        let link = self.field("link").filter(|_| self.owner().is_none());
        let link = link.and_then(|href| href.strip_prefix("namespaces/"));
        let ns = link
            .and_then(|rest| rest.split(".html").next())
            .filter(|s| *s != "default");
        Some(match ns {
            Some(ns) if !ns.is_empty() => format!("{}\\{short}", ns.replace('-', "\\")),
            _ => short.to_string(),
        })
    }
}

/// An argument of a signature, with its position.
#[derive(Clone, Copy)]
pub(crate) struct Argument<'a> {
    /// The position among the arguments, from zero.
    pub(crate) at: usize,
    /// The argument's values.
    member: &'a Member,
}

impl<'a> Argument<'a> {
    /// The name without its `$`.
    pub(crate) fn name(&self) -> &'a str {
        let name = self.member.values.text("name").unwrap_or("");
        name.trim_start_matches('$')
    }

    /// The type the argument shows.
    pub(crate) fn ty(&self) -> Option<&'a str> {
        self.member.values.text("type")
    }

    /// Whether the argument's text holds the mark, such as `...` or `&`.
    pub(crate) fn shows(&self, mark: &str) -> bool {
        self.member.values.text("text").unwrap_or("").contains(mark)
    }

    /// The default: the text after the first `=`, without a closing `]`.
    pub(crate) fn default(&self) -> Option<String> {
        let (_, after) = self.member.values.text("raw")?.split_once('=')?;
        let default = after.trim().trim_end_matches(']').trim();
        (!default.is_empty()).then(|| default.to_string())
    }

    /// Whether the argument may be left out: it is shown in `[...]` or has a default.
    pub(crate) fn optional(&self) -> bool {
        self.shows("[") || self.default().is_some()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
