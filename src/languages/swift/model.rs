//! The typed values of the Swift adapter. The page model is what one DocC page gives: its path,
//! declaration, badges and supertype links. The graph shapes are the symbol-graph records the
//! converter reads, which the graphs are built from. Nothing here is parsed from JSON.

use std::iter::once;

/// The canonical path of a DocC page: the module first, then the containers, then the symbol's own
/// name. A name may itself hold dots, as an operator does.
#[derive(Clone, Default)]
pub(crate) struct DocPath(Vec<String>);

impl DocPath {
    /// The canonical path. A member's title carries its container (`Mode.fast`), so that prefix is
    /// removed from the name.
    pub(crate) fn canonical(ancestors: Vec<String>, title: String) -> Self {
        let containers: Vec<String> = ancestors.iter().skip(1).cloned().collect();
        let prefixes = [
            containers.join("."),
            containers.last().cloned().unwrap_or_default(),
        ];
        let own = prefixes
            .iter()
            .filter(|p| !p.is_empty())
            .find_map(|p| title.strip_prefix(&format!("{p}.")))
            .map(str::to_string)
            .unwrap_or(title);
        Self(ancestors.into_iter().chain(once(own)).collect())
    }

    /// Whether the page sits below the module, which is what a parent-less symbol never does.
    pub(crate) fn is_nested(&self) -> bool {
        self.0.len() > 1
    }

    /// The symbol's own name, which may itself hold dots (an operator).
    pub(crate) fn name(&self) -> &str {
        self.0.last().map(String::as_str).unwrap_or_default()
    }

    /// The dotted path.
    pub(crate) fn dotted(&self) -> String {
        self.0.join(".")
    }

    /// The components of the dotted path. The name is kept whole, so an operator with dots stays
    /// one component.
    pub(crate) fn components(&self) -> Vec<String> {
        let dotted = self.dotted();
        let prefix = dotted.strip_suffix(self.name()).unwrap_or_default();
        prefix
            .trim_end_matches('.')
            .split('.')
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .chain(once(self.name().to_string()))
            .collect()
    }

    /// The `/`-separated key of the page, which stands in for a USR.
    pub(crate) fn key(&self) -> String {
        self.components().join("/")
    }
}

/// The key of a DocC URL: the lowercase path below `documentation/`, which stands in for the page.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct UrlKey(String);

impl UrlKey {
    /// The key of a URL or href, or `None` when it does not point below `documentation/`.
    pub(crate) fn parse(url: &str) -> Option<Self> {
        let (_, tail) = url.split_once("/documentation/")?;
        let tail = tail.split(['?', '#']).next().unwrap_or(tail);
        let bytes = percent_decode(tail.trim_matches('/').as_bytes());
        Some(Self(String::from_utf8_lossy(&bytes).to_lowercase()))
    }

    /// The key as text.
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

/// Decodes `%XX` escapes. A malformed escape is kept as written.
fn percent_decode(bytes: &[u8]) -> Vec<u8> {
    match bytes {
        [b'%', hi, lo, rest @ ..] => match hex_byte(&[*hi, *lo]) {
            Some(value) => once(value).chain(percent_decode(rest)).collect(),
            None => once(b'%').chain(percent_decode(&bytes[1..])).collect(),
        },
        [first, rest @ ..] => once(*first).chain(percent_decode(rest)).collect(),
        [] => vec![],
    }
}

/// The byte two hex digits name, or `None` when they are not hex.
fn hex_byte(digits: &[u8; 2]) -> Option<u8> {
    std::str::from_utf8(digits)
        .ok()
        .and_then(|h| u8::from_str_radix(h, 16).ok())
}

/// A protocol member's requirement, from its badge.
#[derive(Clone, Copy)]
pub(crate) enum Requirement {
    /// The member must be implemented.
    Required,
    /// The member may be implemented.
    Optional,
}

impl Requirement {
    /// The requirement a badge names, or `None` for any other text.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text {
            "Required" => Some(Self::Required),
            "Optional" => Some(Self::Optional),
            _ => None,
        }
    }

    /// The relationship kind the requirement is recorded as.
    pub(crate) fn relationship(self) -> &'static str {
        match self {
            Self::Required => "requirementOf",
            Self::Optional => "optionalRequirementOf",
        }
    }
}

/// One `Conforms To` or `Inherits From` entry of a page, as the page lists it.
pub(crate) struct Supertype {
    /// The relationship kind, `conformsTo` or `inheritsFrom`.
    pub(crate) relation: &'static str,
    /// The key of the page the entry links to, when it links at all.
    pub(crate) link: Option<UrlKey>,
    /// The entry's text as shown.
    pub(crate) text: String,
}

/// One rendered DocC page read into the fields the graphs need. The kind is the `swift.*` kind the
/// eyebrow names, or `module` for a framework page.
pub(crate) struct DocPage {
    /// The `swift.*` kind, or `module`.
    pub(crate) kind: &'static str,
    /// The canonical path: the module, the containers, then the name.
    pub(crate) path: DocPath,
    /// The key of the page's canonical URL, used to match links.
    pub(crate) url: UrlKey,
    /// The declaration tokens.
    pub(crate) decl: Vec<Frag>,
    /// The generic parameters and constraints the declaration writes.
    pub(crate) generics: Option<Generics>,
    /// The platform versions the page lists.
    pub(crate) platforms: Vec<Availability>,
    /// Whether the page shows an unconditional deprecation badge.
    pub(crate) deprecated: bool,
    /// The requirement badge of a protocol member.
    pub(crate) requirement: Option<Requirement>,
    /// The `Conforms To` and `Inherits From` entries.
    pub(crate) supers: Vec<Supertype>,
    /// The abstract and body paragraphs, one per line, when there is any prose.
    pub(crate) docs: Option<String>,
}

/// A platform and the version a symbol was introduced in.
#[derive(Clone)]
pub(crate) struct Availability {
    /// The platform name, such as `macOS`, or `*` for every platform.
    pub(crate) domain: String,
    /// The version the symbol arrived in on the platform, when the page gives one.
    pub(crate) introduced: Option<Version>,
    /// Whether the page shows the symbol as deprecated on every platform.
    pub(crate) unconditionally_deprecated: bool,
}

/// A major and minor version, as a platform availability gives it.
#[derive(Clone, Copy)]
pub(crate) struct Version {
    /// The major part.
    pub(crate) major: u64,
    /// The minor part.
    pub(crate) minor: u64,
}

/// A semantic version with a patch part, as a graph header gives it.
#[derive(Clone, Copy)]
pub(crate) struct Ver {
    /// The major part.
    pub(crate) major: u64,
    /// The minor part.
    pub(crate) minor: u64,
    /// The patch part.
    pub(crate) patch: u64,
}

/// The doc comment of a symbol.
#[derive(Clone, Default)]
pub(crate) struct Doc {
    /// The lines of the comment.
    pub(crate) lines: Vec<DocLine>,
}

/// One line of a doc comment.
#[derive(Clone)]
pub(crate) struct DocLine {
    /// The text of the line.
    pub(crate) text: String,
}

/// One token of a declaration: its class, its spelling and the precise USR it refers to.
#[derive(Clone, Default)]
pub(crate) struct Frag {
    /// The token class: `keyword`, `identifier`, `typeIdentifier`, `attribute`, `text`, ...
    pub(crate) kind: String,
    /// The text of the token exactly as written.
    pub(crate) spelling: String,
    /// The precise USR a type token refers to, when the tool resolved one.
    pub(crate) precise: Option<String>,
}

/// The signature of a callable: its parameters and its return tokens.
#[derive(Clone, Default)]
pub(crate) struct FnSig {
    /// The parameters in declaration order.
    pub(crate) parameters: Vec<FnParam>,
    /// The tokens of the return type.
    pub(crate) returns: Vec<Frag>,
}

/// One parameter of a callable signature.
#[derive(Clone, Default)]
pub(crate) struct FnParam {
    /// The declaration tokens of the parameter.
    pub(crate) decl: Vec<Frag>,
}

/// The generic parameters and the constraints a symbol declares.
#[derive(Clone, Default)]
pub(crate) struct Generics {
    /// The generic parameters the symbol declares.
    pub(crate) parameters: Vec<GParam>,
    /// The constraints written on them.
    pub(crate) constraints: Vec<GConstraint>,
}

/// One generic parameter: its name, its position and the depth of the scope that declares it.
#[derive(Clone)]
pub(crate) struct GParam {
    /// The parameter name, such as `T`.
    pub(crate) name: String,
    /// The position of the parameter among its siblings.
    pub(crate) index: u64,
    /// The depth of the scope that declares the parameter.
    pub(crate) depth: u64,
}

/// One generic constraint, such as `T: Hashable` or `T == U`.
#[derive(Clone)]
pub(crate) struct GConstraint {
    /// The constraint kind: `conformance`, `superclass` or `sameType`.
    pub(crate) kind: String,
    /// The constrained name.
    pub(crate) lhs: String,
    /// The bound or the type it must equal.
    pub(crate) rhs: String,
}

/// The availability and kind facts a symbol record carries beyond its declaration.
#[derive(Clone)]
pub(crate) struct ExtInfo {
    /// The module the extended type lives in.
    pub(crate) module: Option<String>,
    /// The kind of the extended type.
    pub(crate) type_kind: Option<String>,
}

/// The unique reference of a symbol.
#[derive(Clone)]
pub(crate) struct Ident {
    /// The USR that identifies the symbol across the graphs.
    pub(crate) precise: String,
}

/// The kind of a symbol, as the graph names it.
#[derive(Clone)]
pub(crate) struct KindInfo {
    /// The kind identifier, such as `swift.struct`.
    pub(crate) identifier: String,
}

/// One symbol record of a graph, with the fields the converter reads.
#[derive(Clone)]
pub(crate) struct Sym {
    /// The symbol kind, such as `swift.method`.
    pub(crate) kind: KindInfo,
    /// The unique symbol reference.
    pub(crate) identifier: Ident,
    /// The qualified name, one component per entry.
    pub(crate) path: Vec<String>,
    /// The declaration as tokens.
    pub(crate) decl: Vec<Frag>,
    /// The access level written in the source.
    pub(crate) access: String,
    /// The doc comment, when the symbol has one.
    pub(crate) doc: Option<Doc>,
    /// The function signature, for callables.
    pub(crate) sig: Option<FnSig>,
    /// The generic parameters and constraints the symbol declares.
    pub(crate) generics: Option<Generics>,
    /// The availability entries of the symbol.
    pub(crate) availability: Vec<Availability>,
    /// The extension record, for members of an extension.
    pub(crate) ext_info: Option<ExtInfo>,
    /// Whether the symbol is part of a special-purpose interface.
    pub(crate) spi: Option<bool>,
    /// Generic parameters of the enclosing types (not this symbol's own), filled in from the
    /// `memberOf` relationships before conversion.
    pub(crate) outer_tparams: Vec<String>,
}

/// One relationship between two symbols of a graph.
#[derive(Clone)]
pub(crate) struct Rel {
    /// The relationship kind, such as `memberOf` or `conformsTo`.
    pub(crate) kind: String,
    /// The USR of the symbol the relationship starts from.
    pub(crate) source: String,
    /// The USR of the symbol it points to.
    pub(crate) target: String,
    /// The name to use when the target is not in the input.
    pub(crate) fallback: Option<String>,
}

/// The module a graph describes.
pub(crate) struct ModuleInfo {
    /// The module name.
    pub(crate) name: String,
}

/// The header of a graph: the format version and the generator.
pub(crate) struct Meta {
    /// The format version of the graph.
    pub(crate) format_version: Option<Ver>,
    /// The tool that wrote the graph.
    pub(crate) generator: Option<String>,
}

/// One graph: the header, the module it describes, and its records.
pub(crate) struct Graph {
    /// The format and generator the graph was written with.
    pub(crate) metadata: Option<Meta>,
    /// The module the graph describes.
    pub(crate) module: ModuleInfo,
    /// The symbols of the graph.
    pub(crate) symbols: Vec<Sym>,
    /// The relationships between the symbols.
    pub(crate) relationships: Vec<Rel>,
}

#[cfg(test)]
#[path = "model.test.rs"]
mod tests;
