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

/// The TypeScript signature of an object entry: the parsed signature text and parameter defaults.
#[derive(Default)]
pub(crate) struct TsSig {
    pub(crate) sig: HtmlSig,
    pub(crate) defaults: Vec<(String, String)>,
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
