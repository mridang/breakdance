//! One constant of a YARD page: its name, its docstring and its value.

use super::docstring::Docstring;
use super::element::Element;
use crate::base::html::Entry;
use crate::languages::ruby::dump::{Access, RbSig};

/// A constant, read from its `dt` and the `dd` after it.
#[derive(Default)]
pub(crate) struct Constant {
    pub(crate) name: String,
    pub(crate) docs: Option<String>,
    pub(crate) value: Option<String>,
}

impl Constant {
    const SUFFIX: &'static str = "-constant";
    const DOCSTRING: &'static str = ".docstring";

    /// The constant a `dt` names, from its id `<name>-constant`; none for any other term.
    pub(crate) fn from_term(term: Element<'_>) -> Option<Self> {
        let name = term.attr("id")?.strip_suffix(Self::SUFFIX)?.to_string();
        Some(Self {
            name,
            docs: term
                .first(Self::DOCSTRING)
                .and_then(|d| Docstring::new(d).text()),
            value: None,
        })
    }

    /// The entry of this constant under the type `owner`. YARD marks no constant visibility, so
    /// constants are public.
    pub(crate) fn entry(&self, owner: &str) -> Entry<RbSig> {
        let sig = RbSig {
            visibility: Some(Access::Public),
            value: self.value.clone(),
            ..Default::default()
        };
        let mut e = Entry::new("constant", format!("{owner}::{}", self.name), vec![], sig);
        e.name = self.name.clone();
        e.docs = self.docs.clone();
        e
    }
}
