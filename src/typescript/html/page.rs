//! Page, entry and context types for the TypeDoc HTML reader.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PageKind {
    Class,
    Interface,
    Enum,
    Function,
    Variable,
    TypeAlias,
    Namespace,
    Module,
}

pub(crate) struct HtmlPage {
    pub(crate) kind: PageKind,
    pub(crate) name: String,
    /// Names above this declaration in the breadcrumb (its namespace or module).
    pub(crate) owner: Vec<String>,
    /// Symbol id of the declaration, `Ns.Name` for a namespace member.
    pub(crate) id: String,
    /// `<T extends X>` as printed after the name in the title.
    pub(crate) generics: Option<String>,
    pub(crate) is_abstract: bool,
    pub(crate) is_const: bool,
    /// Every tag label printed in the title (`Abstract`, `Const`, `Internal`...).
    pub(crate) labels: Vec<String>,
}

/// One signature of a member or function, with everything read from its container.
pub(crate) struct SigEntry {
    pub(crate) kind: Option<String>,
    pub(crate) sig: HtmlSig,
    pub(crate) doc: HtmlDoc,
    pub(crate) location: Option<Location>,
    pub(crate) relations: Vec<(&'static str, String)>,
    pub(crate) defaults: Vec<(String, String)>,
}

/// One supertype as listed on a page: its relation, its text and the page ids its links name.
pub(crate) struct HtmlSuper {
    pub(crate) relation: String,
    pub(crate) text: String,
    pub(crate) targets: Vec<String>,
}

/// The TypeScript data of an object entry: the parsed signature text and parameter defaults, and
/// what was read next to the declaration (placement, doc tags, location, relations, supertypes).
#[derive(Default)]
pub(crate) struct TsSig {
    pub(crate) sig: HtmlSig,
    pub(crate) defaults: Vec<(String, String)>,
    pub(crate) parent: Option<String>,
    pub(crate) visibility: Option<Visibility>,
    pub(crate) modifiers: Vec<String>,
    pub(crate) deprecated: Option<Deprecation>,
    pub(crate) internal: bool,
    pub(crate) annotations: Vec<String>,
    pub(crate) location: Option<Location>,
    /// `Inherited from`-style notes: the relation key and the label it names.
    pub(crate) notes: Vec<(&'static str, String)>,
    pub(crate) supertypes: Vec<HtmlSuper>,
    /// `get`, `set` or `get/set` on a property merged from accessors.
    pub(crate) accessor: Option<&'static str>,
    /// The package title of the page, on every entry of the page.
    pub(crate) package: Option<String>,
    /// Why an unresolved note could not be read into a symbol.
    pub(crate) reason: Option<String>,
}

/// Where a symbol goes: its name, id base, owner and placement.
pub(crate) struct Slot {
    pub(crate) name: String,
    pub(crate) base: String,
    pub(crate) parent: Option<String>,
    pub(crate) visibility: Visibility,
    pub(crate) modifiers: Vec<String>,
}

pub(crate) struct HtmlCtx {
    pub(crate) known: HashSet<String>,
    pub(crate) used: HashSet<String>,
    pub(crate) out: Vec<Symbol>,
    pub(crate) unresolved: Vec<Unresolved>,
}
