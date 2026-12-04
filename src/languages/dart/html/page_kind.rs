//! What a `dart doc` page is, from its heading and its description: the library, one declaration,
//! a member's own page, or a typedef (which the library page already gives).

use super::decl_page::DeclPage;
use super::doc::Doc;
use super::heading::Heading;
use super::library_page::LibraryPage;
use super::member_page::MemberPage;
use crate::languages::dart::package::Kind;

/// The page objects a dartdoc page can be.
pub(crate) enum PageKind<'a> {
    Library(LibraryPage<'a>),
    Declaration(DeclPage<'a>),
    Member(MemberPage),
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
        if is_decl {
            let word = heading
                .after_name()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            return match declaration_word(&word).unwrap_or(kind) {
                "typedef" => Some(Self::Typedef),
                k => Some(Self::Declaration(DeclPage::new(
                    main,
                    Kind::declaration(k)?,
                    name,
                    library,
                    dir,
                ))),
            };
        }
        Some(Self::Member(MemberPage::read(
            main, &desc, &library, &heading,
        )))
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
