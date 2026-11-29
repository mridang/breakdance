//! Doc, signature and parameter records read back from TypeDoc HTML pages.

use super::*;

/// Parsed doc comment of one declaration or member.
#[derive(Default, Clone)]
pub(crate) struct HtmlDoc {
    pub(crate) docs: Option<String>,
    pub(crate) deprecated: Option<Deprecation>,
    pub(crate) internal: bool,
    pub(crate) annotations: Vec<String>,
}

#[derive(Default, Clone)]
pub(crate) struct HtmlSig {
    pub(crate) optional: bool,
    pub(crate) tparams: Option<String>,
    /// `None` for a property, variable or alias; `Some` for anything callable.
    pub(crate) params: Option<Vec<HtmlParam>>,
    /// Property/variable/alias type, or the return type of a callable.
    pub(crate) ty: Option<String>,
    pub(crate) value: Option<String>,
    /// Inside `[...]` of an index signature.
    pub(crate) index_key: Option<String>,
}

#[derive(Clone)]
pub(crate) struct HtmlParam {
    pub(crate) name: String,
    pub(crate) rest: bool,
    pub(crate) optional: bool,
    pub(crate) ty: Option<String>,
}
