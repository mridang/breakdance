//! A symbol that exists in the new snapshot only, and the facts about where it was added.

use crate::ir::vocab::SymbolKind;
use crate::languages::php::rules::facts::comparison::Comparison;
use crate::languages::php::rules::facts::symbol::Symbol;

/// One symbol that the new snapshot has and the old one does not, with the comparison it is in.
#[derive(Clone, Copy)]
pub(crate) struct Addition<'a> {
    pub(crate) comparison: &'a Comparison,
    /// Qualified name of the added symbol.
    pub(crate) qualified: &'a str,
    pub(crate) symbol: &'a Symbol,
}

impl Addition<'_> {
    /// A method that the new snapshot declares in an interface. Its detail is always `added`.
    pub(crate) fn is_interface_method(&self) -> Vec<String> {
        let in_interface = self
            .comparison
            .new
            .parent_of(self.symbol)
            .is_some_and(|owner| owner.is_kind(SymbolKind::Interface));
        if self.symbol.is_kind(SymbolKind::Method) && in_interface {
            vec!["added".to_string()]
        } else {
            vec![]
        }
    }
}
