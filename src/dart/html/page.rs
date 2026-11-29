//! The kinds of `dart doc` page, and the readers of a heading and a member page.

use super::dom::sel;
use scraper::ElementRef;

use super::super::json::norm;

/// What a page is: the library, one declaration with its kind, a member's own page, or a
/// typedef (the library page already gives the typedef, so its page is not read).
pub(super) enum Page {
    Library {
        name: String,
        dir: String,
        entry: Option<String>,
    },
    Decl {
        kind: String,
        name: String,
        library: String,
        /// The directory of the library page the declaration is documented in (`types_a`).
        dir: String,
    },
    /// A member's page. Its `Implementation` source is the declaration, which carries the
    /// annotations (`@visibleForTesting`, `@internal`, `@Deprecated(...)`) and the `factory`
    /// keyword that the summary rows leave out. `owner` is the class, mixin, enum, extension
    /// or, for a top-level member, the library.
    Member {
        owner: String,
        name: String,
        source: String,
    },
    Typedef,
}

/// Drops `<...>` (type arguments and bounds) from a heading.
pub(super) fn strip_generics(s: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for c in s.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    norm(&out)
}

/// The declaration kind a heading names, tested in the order the words are read.
pub(super) fn declaration_word(word: &str) -> Option<&'static str> {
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

/// The page of a member: its owner is named in the description, its name is the heading without
/// its owner, and its declaration is the source block of the page. A member heading is `Owner.name`
/// for a constructor, or `name`.
pub(super) fn member_page(main: ElementRef, desc: &str, library: &str, raw_span: &str) -> Page {
    let owner = desc
        .split(" from Class ")
        .nth(1)
        .or_else(|| desc.split(" from the ").nth(1))
        .and_then(|r| r.split_whitespace().next())
        .unwrap_or(library)
        .to_string();
    let name = strip_generics(raw_span);
    let name = name
        .strip_prefix("operator ")
        .map(str::to_string)
        .unwrap_or_else(|| name.rsplit('.').next().unwrap_or("").to_string());
    let source = main
        .select(&sel("pre"))
        .next()
        .map(|p| p.text().collect::<String>())
        .unwrap_or_default();
    Page::Member {
        owner,
        name,
        source,
    }
}
