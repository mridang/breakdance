//! The DocC page reader: one rendered page, which documents a module or a symbol, read into its
//! page model. The canonical path comes from the breadcrumb and the title, the declaration from the
//! rendered code, the badges from the availability and requirement markers, and the supertypes
//! from the `Conforms To` and `Inherits From` sections. A page that documents neither reads as
//! nothing.

use super::model::{Availability, DocPage, DocPath, Frag, Requirement, Supertype, UrlKey, Version};
use super::signature::{generics_of, has_word};
use crate::base::html::Node;
use scraper::ElementRef;

/// The eyebrow above the title, which names the kind of page.
const EYEBROW: &str = ".topictitle .eyebrow";
/// The title of the page.
const TITLE: &str = ".topictitle h1.title";
/// The canonical URL of the page, in its `content` attribute.
const CANONICAL_URL: &str = "meta[property='og:url']";
/// The links to the parent items of the breadcrumb.
const ANCESTORS: &str = ".hierarchy-item a.parent";
/// The rendered code of the declaration section.
const CODE: &str = "section.declaration pre.source code";
/// The platform availability entries.
const PLATFORM: &str = ".availability .platform";
/// The deprecation badge that follows the title.
const DEPRECATED: &str = ".current ~ .badge-deprecated";
/// The `Required` or `Optional` badge of a protocol member.
const REQUIREMENT: &str = ".requirement-metadata strong";
/// The abstract of the page.
const ABSTRACT: &str = ".abstract";
/// The body paragraphs of the page.
const PARAGRAPH: &str = ".primary-content .content p";
/// The containers whose paragraphs are not part of the prose.
const SKIPPED: &[&str] = &["dl", "aside"];
/// The sections of the page that list related entries.
const SECTION: &str = ".contenttable-section";
/// The title of a relationship section.
const SECTION_TITLE: &str = "h3.contenttable-title";
/// One entry of a relationship section.
const ITEM: &str = "li.relationships-item";
/// The link an entry carries.
const LINK: &str = "a";

/// Reads one rendered page into its page model, or `None` for a page that documents no symbol and
/// no module (an API collection, an article).
pub(crate) fn read_page(root: Node) -> Option<DocPage> {
    let eyebrow = root.first(EYEBROW)?.text();
    let title = root.first(TITLE)?.text();
    let url = root
        .first(CANONICAL_URL)?
        .attr("content")
        .and_then(UrlKey::parse)?;
    let path = DocPath::canonical(ancestors(root), title);
    let decl = declaration(root);
    let kind = eyebrow_kind(&eyebrow, path.is_nested(), &decl)?;
    Some(DocPage {
        kind,
        generics: generics_of(&decl),
        platforms: platforms(root),
        deprecated: root.first(DEPRECATED).is_some(),
        requirement: root
            .first(REQUIREMENT)
            .and_then(|e| Requirement::parse(&e.text())),
        supers: supertypes(root),
        docs: prose(root),
        path,
        url,
        decl,
    })
}

/// The breadcrumb names above the page, the module first.
fn ancestors(root: Node) -> Vec<String> {
    root.all(ANCESTORS).into_iter().map(|e| e.text()).collect()
}

/// The `swift.*` kind an eyebrow names, or `None` for a page that is not a symbol or a module. An
/// operator is a static method when its declaration says `static`, a free function when it has no
/// parent, and a method otherwise.
fn eyebrow_kind(eyebrow: &str, nested: bool, decl: &[Frag]) -> Option<&'static str> {
    let is_static = has_word(decl, "static");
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

/// The declaration tokens of the page, or none when the page has no declaration.
fn declaration(root: Node) -> Vec<Frag> {
    root.first(CODE).map(gather).unwrap_or_default()
}

/// The tokens under an element. Text outside any token class is plain text, and wrapping elements
/// are walked through.
fn gather(node: Node) -> Vec<Frag> {
    node.0
        .children()
        .flat_map(|child| match ElementRef::wrap(child) {
            Some(el) => {
                let el = Node(el);
                match token_kind(el.attr("class").unwrap_or("")) {
                    Some(kind) => token(kind, raw_text(el)),
                    None => gather(el),
                }
            }
            None => child
                .value()
                .as_text()
                .map(|text| token("text", text.to_string()))
                .unwrap_or_default(),
        })
        .collect()
}

/// The text of an element exactly as the page wrote it, with no whitespace collapsed. The shared
/// `Node::text` collapses whitespace, which a declaration must keep.
fn raw_text(node: Node) -> String {
    node.0.text().collect()
}

/// The declaration token of the kind with the spelling, or nothing for an empty spelling.
fn token(kind: &str, spelling: String) -> Vec<Frag> {
    if spelling.is_empty() {
        vec![]
    } else {
        vec![Frag {
            kind: kind.into(),
            spelling,
            precise: None,
        }]
    }
}

/// The declaration kind of a DocC token class, or `None` for an element that is not a token. A
/// class starting with `token-` that is not a known one is plain text.
fn token_kind(class: &str) -> Option<&'static str> {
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

/// The platform versions the page lists, each as an availability entry with its introduced
/// version. Anything that is not `macOS 12.0+` is skipped.
fn platforms(root: Node) -> Vec<Availability> {
    root.all(PLATFORM)
        .into_iter()
        .filter_map(|p| platform(&p.text()))
        .collect()
}

/// One platform entry such as `macOS 12.0+`: the domain and the major and minor version.
fn platform(text: &str) -> Option<Availability> {
    let (domain, rest) = text.split_once(' ')?;
    let version: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let parts: Vec<Option<u64>> = version.split('.').map(|p| p.parse().ok()).collect();
    let major = parts.first().copied().flatten()?;
    let minor = parts.get(1).copied().flatten().unwrap_or(0);
    Some(Availability {
        domain: domain.into(),
        introduced: Some(Version { major, minor }),
        unconditionally_deprecated: false,
    })
}

/// The prose of the page, one paragraph per line: the abstract, then the body paragraphs.
/// Paragraphs inside a list or an aside are left out, and empty ones are dropped. `None` when no
/// prose is left.
fn prose(root: Node) -> Option<String> {
    let abstract_text = root.first(ABSTRACT).map(|e| e.text());
    let paragraphs = root
        .all(PARAGRAPH)
        .into_iter()
        .filter(|p| !p.ancestors().iter().any(|a| SKIPPED.contains(&a.tag())))
        .map(|p| p.text());
    let text = abstract_text
        .into_iter()
        .chain(paragraphs)
        .filter(|d| !d.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    (!text.is_empty()).then_some(text)
}

/// The entries of the `Conforms To` and `Inherits From` sections, in page order.
fn supertypes(root: Node) -> Vec<Supertype> {
    root.all(SECTION)
        .into_iter()
        .flat_map(section_supertypes)
        .collect()
}

/// The entries of one relationship section. A section that is not one of the two is skipped.
fn section_supertypes(section: Node) -> Vec<Supertype> {
    let relation = section
        .first(SECTION_TITLE)
        .and_then(|title| relation_of(&title.text()));
    match relation {
        Some(relation) => section
            .all(ITEM)
            .into_iter()
            .map(|item| Supertype {
                relation,
                link: item
                    .first(LINK)
                    .and_then(|a| a.attr("href"))
                    .and_then(UrlKey::parse),
                text: item.text(),
            })
            .collect(),
        None => vec![],
    }
}

/// The relationship kind a section title names, or `None` for a section that is not one.
fn relation_of(title: &str) -> Option<&'static str> {
    match title {
        "Conforms To" => Some("conformsTo"),
        "Inherits From" => Some("inheritsFrom"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "symbol_page.test.rs"]
mod tests;
