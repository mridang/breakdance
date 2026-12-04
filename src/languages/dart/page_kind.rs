//! What a `dart doc` page is, from its heading and its description: the library, one declaration,
//! a member's own page, or a typedef (which the library page already gives). Also the page-level
//! reads every kind shares: the package name, the entry file, the description and the links.

use super::decl_page::DeclPage;
use super::docs::raw_text;
use super::library_page::LibraryPage;
use super::member_page::MemberPage;
use super::model::Kind;
use crate::base::html::{Node, collapse_whitespace};

/// The main content and the page-level facts a `dart doc` page states.
pub(crate) struct Doc<'a> {
    /// The root element of the page.
    root: Node<'a>,
}

impl<'a> Doc<'a> {
    /// The main content of every dartdoc page.
    const MAIN: &'static str = "#dartdoc-main-content";
    /// The package name the page names.
    const PACKAGE: &'static str = ".package-name";
    /// The breadcrumb that names the entry file of a library.
    const CRUMB: &'static str = ".self-crumb";
    /// The description meta tag.
    const DESCRIPTION: &'static str = "meta[name=description]";
    /// The type parameters a heading declares.
    const TYPE_PARAM: &'static str = "h1 .type-parameter";
    /// Every link with a target.
    const LINK: &'static str = "a[href]";

    /// The page whose document root is `root`.
    pub(crate) fn new(root: Node<'a>) -> Self {
        Self { root }
    }

    /// The main content of the page, when it has one.
    pub(crate) fn main(&self) -> Option<Node<'a>> {
        self.root.first(Self::MAIN)
    }

    /// The package name the page gives, when it has a package name element at all.
    pub(crate) fn package_name(&self) -> Option<String> {
        self.root.first(Self::PACKAGE).map(|e| e.text())
    }

    /// The entry file the library breadcrumb names, when it names a Dart file.
    pub(crate) fn entry_file(&self) -> Option<String> {
        self.root
            .first(Self::CRUMB)
            .map(|e| e.text())
            .filter(|e| e.ends_with(".dart"))
    }

    /// The content of the description meta tag, or the empty string.
    pub(crate) fn description(&self) -> String {
        self.root
            .first(Self::DESCRIPTION)
            .and_then(|m| m.attr("content"))
            .unwrap_or("")
            .to_string()
    }

    /// The `href` of every link on the page.
    pub(crate) fn hrefs(&self) -> Vec<String> {
        self.root
            .all(Self::LINK)
            .iter()
            .filter_map(|a| a.attr("href").map(String::from))
            .collect()
    }

    /// The names of the type parameters the page's headings declare.
    pub(crate) fn type_parameter_names(&self) -> Vec<String> {
        self.root
            .all(Self::TYPE_PARAM)
            .iter()
            .filter_map(|p| p.text().split_whitespace().next().map(String::from))
            .collect()
    }
}

/// The heading of the main content: the `h1`, and the `span` that holds the object's name.
pub(crate) struct Heading<'a> {
    /// The `h1` of the main content.
    h1: Node<'a>,
    /// The span inside the `h1` that names the object.
    span: Node<'a>,
}

impl<'a> Heading<'a> {
    /// The heading element.
    const H1: &'static str = "h1";
    /// The span that names the object.
    const SPAN: &'static str = "span";

    /// The heading of the main content, when it has an `h1` with a span.
    pub(crate) fn read(main: Node<'a>) -> Option<Self> {
        let h1 = main.first(Self::H1)?;
        let span = h1.first(Self::SPAN)?;
        Some(Self { h1, span })
    }

    /// The kind the span names, from its `kind-*` class.
    pub(crate) fn kind(&self) -> Option<&'a str> {
        self.span
            .attr("class")?
            .split_whitespace()
            .find_map(|c| c.strip_prefix("kind-"))
    }

    /// The name of the object, with its type arguments and bounds dropped.
    pub(crate) fn name(&self) -> String {
        strip_generics(&raw_text(self.span))
    }

    /// The heading text after the name: a declaration's word (`class`, `mixin`, ...).
    pub(crate) fn after_name(&self) -> String {
        let span = raw_text(self.span);
        raw_text(self.h1)
            .split_once(span.as_str())
            .map(|(_, after)| after.to_string())
            .unwrap_or_default()
    }
}

/// The page objects a dartdoc page can be.
pub(crate) enum PageKind<'a> {
    /// A library page.
    Library(LibraryPage<'a>),
    /// A class, enum, mixin, extension or extension type page.
    Declaration(DeclPage<'a>),
    /// A member's own page.
    Member(MemberPage),
    /// A typedef page, which the library page already gives.
    Typedef,
}

impl<'a> PageKind<'a> {
    /// What the page is, or `None` for a page with no main content or a heading of no known kind.
    pub(crate) fn of(doc: &Doc<'a>) -> Option<Self> {
        let main = doc.main()?;
        let dir = main
            .attr("data-below-sidebar")
            .and_then(|a| a.split('/').next())
            .unwrap_or("")
            .to_string();
        let heading = Heading::read(main)?;
        let kind = heading.kind()?;
        let name = heading.name();
        if kind == "library" {
            return Some(Self::Library(LibraryPage::new(
                main,
                name,
                dir,
                doc.entry_file(),
            )));
        }
        let desc = doc.description();
        let library = desc
            .split(" from the ")
            .nth(1)
            .and_then(|r| r.split(" library").next())
            .unwrap_or(&dir)
            .to_string();
        let is_decl = matches!(
            kind,
            "class" | "enum" | "mixin" | "extension" | "extension-type" | "typedef"
        );
        if !is_decl {
            return Some(Self::Member(MemberPage::read(
                main, &desc, &library, &heading,
            )));
        }
        let word = heading
            .after_name()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        match declaration_word(&word).unwrap_or(kind) {
            "typedef" => Some(Self::Typedef),
            k => Some(Self::Declaration(DeclPage::new(
                main,
                Kind::declaration(k)?,
                name,
                library,
                dir,
            ))),
        }
    }
}

/// The declaration word a heading names, tested in the order the words are read.
fn declaration_word(word: &str) -> Option<&'static str> {
    if word.contains("extension type") {
        Some("extension-type")
    } else if word.contains("extension") {
        Some("extension")
    } else if word.contains("enum") {
        Some("enum")
    } else if word.contains("typedef") {
        Some("typedef")
    } else if word.contains("class") {
        Some("class")
    } else if word.contains("mixin") {
        Some("mixin")
    } else {
        None
    }
}

/// Drops `<...>` (type arguments and bounds) from a heading, and collapses the whitespace left.
fn strip_generics(s: &str) -> String {
    collapse_whitespace(&outside_angles(s, 0))
}

/// The text of `s` outside every `<...>` group, given the number of groups open before it. A `>`
/// with no group open is dropped and leaves the count at zero.
fn outside_angles(s: &str, depth: usize) -> String {
    match s.chars().next() {
        None => String::new(),
        Some(c) => {
            let rest = &s[c.len_utf8()..];
            match c {
                '<' => outside_angles(rest, depth + 1),
                '>' => outside_angles(rest, depth.saturating_sub(1)),
                _ if depth == 0 => format!("{c}{}", outside_angles(rest, depth)),
                _ => outside_angles(rest, depth),
            }
        }
    }
}
