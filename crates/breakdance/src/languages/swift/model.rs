//! The page model of Swift's DocC input: one documented page, as a reader fills it. The rendered
//! HTML reader and the archive's render JSON reader both produce these values, and everything after
//! that (the symbol, its kind, its declaration and its records) is read from them alone.

use super::decl::Decl;
use super::parser::Generator;
use crate::base::html::blob_location;
use crate::model::Location;
use serde_json::{Value, json};
use std::iter::once;

/// One documented page: a module or a symbol, with its path, declaration, badges and relationships.
pub(crate) struct DocPage {
    /// The generator that read the page.
    generator: Generator,
    /// The `swift.*` kind the heading names, or `module`.
    kind: &'static str,
    /// The canonical path: the module, the containers, then the name kept whole.
    components: Vec<String>,
    /// The key of the canonical URL: the lowercase, decoded path below `documentation/`.
    url: String,
    /// The declaration's tokens, each its class and its spelling, in order.
    tokens: Vec<(String, String)>,
    /// The availability texts, each a domain and a version such as `macOS 12.0+`, or a domain that
    /// the symbol is unavailable on such as `macOS unavailable`.
    platforms: Vec<String>,
    /// The constraints the page lists for a member of a constrained extension, as one sentence.
    constraints: Option<String>,
    /// Whether the page shows the deprecation badge.
    deprecated: bool,
    /// Whether the page documents a member the type only inherits, which DocC synthesizes.
    synthesized: bool,
    /// The requirement badge's text: `Required` or `Optional`.
    requirement: Option<String>,
    /// The declaration's source link, when the page has one.
    source: Option<String>,
    /// The prose: the abstract, then the body paragraphs.
    prose: Vec<String>,
    /// The relationships the page starts.
    relations: Vec<Relation>,
}

/// What a reader reads from one page, for [`DocPage::new`].
pub(crate) struct Parts {
    /// The generator that reads the page.
    pub(crate) generator: Generator,
    /// The heading the page names its kind by, such as `Instance Method` or `Framework`.
    pub(crate) heading: String,
    /// The page's URL as the page gives it.
    pub(crate) url: String,
    /// The titles of the page's ancestors, the module first.
    pub(crate) ancestors: Vec<String>,
    /// The page's own title.
    pub(crate) title: String,
    /// The declaration's tokens, each its class and its spelling.
    pub(crate) tokens: Vec<(String, String)>,
    /// The availability texts, each a domain and a version, or a domain and `unavailable`.
    pub(crate) platforms: Vec<String>,
    /// The constraints of the extension that declares the member, as one sentence such as
    /// `Element conforms to Equatable.`
    pub(crate) constraints: Option<String>,
    /// Whether the page shows the deprecation badge.
    pub(crate) deprecated: bool,
    /// Whether the page documents a member the type only inherits.
    pub(crate) synthesized: bool,
    /// The requirement badge's text, when the page has one.
    pub(crate) requirement: Option<String>,
    /// The declaration's source link, when the page has one.
    pub(crate) source: Option<String>,
    /// The abstract, then the body paragraphs.
    pub(crate) prose: Vec<String>,
    /// The relationships the page starts.
    pub(crate) relations: Vec<Relation>,
}

/// A relationship a page starts: `conformsTo` or `inheritsFrom`, the key of the page it links to
/// when it links to one, and the text of the entry.
pub(crate) struct Relation {
    /// The relationship: `conformsTo` or `inheritsFrom`.
    pub(crate) kind: &'static str,
    /// The key of the page the entry links to.
    pub(crate) link: Option<String>,
    /// The entry's text.
    pub(crate) text: String,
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
    /// The token as a declaration fragment of the symbol-graph format.
    pub(crate) fn json(self) -> Value {
        json!({"kind": self.kind, "spelling": self.spelling})
    }
}

impl DocPage {
    /// The page read from its parts, or none for a page that documents no symbol and no module (an
    /// API collection, an article), or whose URL does not point below `documentation/`.
    pub(crate) fn new(parts: Parts) -> Option<Self> {
        let url = Self::url_key(&parts.url)?;
        let spelled: String = parts.tokens.iter().map(|(_, s)| s.as_str()).collect();
        let is_static = spelled.split_whitespace().any(|w| w == "static");
        let nested = !parts.ancestors.is_empty();
        let kind = Self::kind_of(&parts.heading, nested, is_static)?;
        Some(Self {
            generator: parts.generator,
            kind,
            components: Self::canonical(&parts.ancestors, &parts.title),
            url,
            tokens: parts.tokens,
            platforms: parts.platforms,
            constraints: parts.constraints,
            deprecated: parts.deprecated,
            synthesized: parts.synthesized,
            requirement: parts.requirement,
            source: parts.source,
            prose: parts.prose,
            relations: parts.relations,
        })
    }

    /// The `swift.*` kind a heading names, or none for a page that is not a symbol or a module.
    /// An operator is a free function outside any parent, and a method inside one: a type method
    /// when its declaration says `static`.
    fn kind_of(heading: &str, nested: bool, is_static: bool) -> Option<&'static str> {
        Some(match heading {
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

    /// The canonical path of a page. A member's title carries its container (`Mode.fast`), and a
    /// nested type's title carries its containers (`Outer.Inner`), so that prefix is dropped from
    /// each name; the breadcrumb is split at its dots, the name is not.
    pub(crate) fn canonical(ancestors: &[String], title: &str) -> Vec<String> {
        let mut path: Vec<String> = vec![];
        for (at, ancestor) in ancestors.iter().enumerate() {
            let name = match at {
                0 => ancestor.as_str(),
                _ => Self::unprefixed(&path[1..], ancestor),
            };
            path.extend(
                name.split('.')
                    .filter(|part| !part.is_empty())
                    .map(String::from),
            );
        }
        let name = Self::unprefixed(path.get(1..).unwrap_or_default(), title);
        path.push(name.to_string());
        path
    }

    /// The title without the containers it starts with: all of them joined by dots, else the
    /// innermost one.
    fn unprefixed<'t>(containers: &[String], title: &'t str) -> &'t str {
        let prefixes = [
            containers.join("."),
            containers.last().cloned().unwrap_or_default(),
        ];
        prefixes
            .iter()
            .filter(|p| !p.is_empty())
            .find_map(|p| title.strip_prefix(&format!("{p}.")))
            .unwrap_or(title)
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
        let tokens = self
            .tokens
            .iter()
            .map(|(kind, spelling)| Token { kind, spelling })
            .collect();
        Decl::new(self.kind, tokens)
    }

    /// The relationship kind the requirement badge of a protocol member names.
    pub(crate) fn requirement(&self) -> Option<&'static str> {
        match self.requirement.as_deref()? {
            "Required" => Some("requirementOf"),
            "Optional" => Some("optionalRequirementOf"),
            _ => None,
        }
    }

    /// Where the declaration's source link points: the path of a blob link, else the file from
    /// the package's first `Sources` directory on, and the first number its fragment holds, if any. DocC writes the link only
    /// when the documentation is built with `--source-service`, as the base URL followed by the
    /// file's path in the checkout and `#L<line>`.
    pub(crate) fn location(&self) -> Option<Location> {
        let link = self.source.as_deref()?;
        let linked = blob_location(link).filter(|found| found.file.ends_with(".swift"));
        if linked.is_some() {
            return linked;
        }
        let (path, fragment) = link.split_once('#').unwrap_or((link, ""));
        let path = path.split('?').next().unwrap_or(path);
        let segments: Vec<&str> = path.split('/').collect();
        let sources = segments.iter().position(|s| *s == "Sources")?;
        let file = segments[sources..].join("/");
        let numbers = fragment.split(|c: char| !c.is_ascii_digit());
        let line = numbers
            .filter_map(|n| n.parse::<u32>().ok())
            .find(|line| *line > 0);
        file.ends_with(".swift").then_some(Location {
            linked: false,
            file,
            line,
        })
    }

    /// The constraints of the extension that declares the member, when the page lists them.
    pub(crate) fn constraints(&self) -> Option<&str> {
        self.constraints.as_deref()
    }

    /// Whether the page shows the deprecation badge after its title.
    pub(crate) fn deprecated(&self) -> bool {
        self.deprecated
    }

    /// Whether the page documents a member that the type only inherits from a protocol.
    pub(crate) fn synthesized(&self) -> bool {
        self.synthesized
    }

    /// The `Conforms To` and `Inherits From` entries, in page order: the relationship kind, the
    /// URL key the entry links to, and the entry's text.
    pub(crate) fn supertypes(&self) -> Vec<(&'static str, Option<String>, &str)> {
        self.relations
            .iter()
            .map(|r| (r.kind, r.link.clone(), r.text.as_str()))
            .collect()
    }

    /// The prose of the page, one paragraph per line: the abstract, then the body paragraphs.
    /// Empty ones are dropped, and none is left when there is no prose.
    pub(crate) fn docs(&self) -> Option<String> {
        let text = self
            .prose
            .iter()
            .map(String::as_str)
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        (!text.is_empty()).then_some(text)
    }

    /// The availability entries: each platform as `macOS 12.0+` lists it with its version, a platform
    /// the symbol is unavailable on, and an
    /// unconditional deprecation for every platform when the badge shows.
    pub(crate) fn availability(&self) -> Vec<Value> {
        let platforms = self.platforms.iter().filter_map(|text| {
            let (domain, rest) = text.split_once(' ')?;
            if rest.trim() == "unavailable" {
                return Some(json!({"domain": domain, "isUnconditionallyUnavailable": true}));
            }
            let digits = rest
                .split(|c: char| !c.is_ascii_digit() && c != '.')
                .next()?;
            let parts: Vec<Option<u64>> = digits.split('.').map(|p| p.parse().ok()).collect();
            let major = parts.first().copied().flatten()?;
            let minor = parts.get(1).copied().flatten().unwrap_or(0);
            let patch = parts.get(2).copied().flatten().unwrap_or(0);
            let mut introduced = json!({"major": major, "minor": minor});
            if patch > 0 {
                introduced["patch"] = json!(patch);
            }
            Some(json!({"domain": domain, "introduced": introduced}))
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
        let precise = format!("{}:{}", self.generator.scheme(), self.key());
        let entries = [
            Some(("kind", json!({"identifier": self.kind}))),
            Some(("identifier", json!({"precise": precise}))),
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

/// The unit tests of this module.
#[cfg(test)]
#[path = "model.test.rs"]
mod tests;
