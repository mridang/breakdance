//! A change as the Dart rules read it: the symbols public on both sides, the class hierarchy
//! both snapshots span, and the checks that several Dart rules share.

use super::hierarchy::Hierarchy;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::{SymbolKind, Visibility};

/// A change as the Dart rules read it. Its hits are sorted and never repeat, and a hit about a
/// symbol both snapshots declare is located where the new snapshot declares it.
pub(crate) struct DartChange<'a> {
    change: &'a Change,
    hierarchy: Hierarchy,
}

impl<'a> DartChange<'a> {
    /// The Dart reading of the change, with the hierarchy of both snapshots.
    pub(crate) fn of(change: &'a Change) -> Self {
        Self {
            change,
            hierarchy: Hierarchy::of(change),
        }
    }

    /// The snapshot before the change.
    pub(crate) fn old(&self) -> &'a Side {
        self.change.old()
    }

    /// The snapshot after the change. Named for the side it returns, not a constructor.
    #[allow(clippy::new_ret_no_self, clippy::wrong_self_convention)]
    pub(crate) fn new(&self) -> &'a Side {
        self.change.new()
    }

    /// The class hierarchy and the names both snapshots know.
    pub(crate) fn hierarchy(&self) -> &Hierarchy {
        &self.hierarchy
    }

    /// Whether the symbol is public and so is every enclosing symbol the side declares. A
    /// symbol whose parent the side does not declare counts as top-level.
    pub(crate) fn is_public(side: &Side, symbol: &Symbol) -> bool {
        symbol.visibility() == Some(Visibility::Public)
            && side
                .parent_of(symbol)
                .is_none_or(|parent| Self::is_public(side, parent))
    }

    /// The public symbols of the old snapshot, in qualified-name order.
    pub(crate) fn old_public(&self) -> Vec<&'a Symbol> {
        let old = self.old();
        old.symbols_by_name()
            .into_iter()
            .filter(|s| Self::is_public(old, s))
            .collect()
    }

    /// The symbols that are public in both snapshots, paired by qualified name.
    pub(crate) fn shared(&self) -> Vec<SymbolPair<'a>> {
        let (old, new) = (self.old(), self.new());
        self.change
            .pairs_by_name(|o| Self::is_public(old, o))
            .into_iter()
            .filter(|pair| Self::is_public(new, pair.new))
            .collect()
    }

    /// One hit at the new symbol for each detail that `grade` finds on a shared pair.
    pub(crate) fn hits<D: IntoIterator<Item = String>>(
        &self,
        grade: impl Fn(SymbolPair<'a>) -> D,
    ) -> Vec<Hit> {
        Hit::distinct(
            self.shared()
                .into_iter()
                .flat_map(|pair| {
                    grade(pair)
                        .into_iter()
                        .map(move |detail| Hit::about(pair.new, detail))
                })
                .collect(),
        )
    }

    /// Like `hits`, for every old and new parameter of a shared pair that `grade` reports on.
    pub(crate) fn param_hits(&self, grade: impl Fn(&Param, &Param) -> Option<String>) -> Vec<Hit> {
        self.hits(|pair| {
            pair.old
                .params()
                .iter()
                .flat_map(|o| pair.new.params().iter().filter_map(|n| grade(o, n)))
                .collect::<Vec<_>>()
        })
    }

    /// A shared symbol of the kind, when one is given, that gains the modifier word. The detail
    /// is `detail`.
    pub(crate) fn gained(&self, kind: Option<SymbolKind>, word: &str, detail: &str) -> Vec<Hit> {
        self.hits(|pair| {
            let kept = kind.is_none_or(|kind| pair.new.is_kind(kind));
            (kept && pair.gained_modifier(word)).then(|| detail.to_string())
        })
    }

    /// The written type of a symbol without a signature that records a type or a value: a
    /// field, property or constant. An absent type reads as empty.
    pub(crate) fn attribute_type(symbol: &Symbol) -> Option<&str> {
        let recorded = symbol.type_text().is_some() || symbol.value_text().is_some();
        (recorded && !symbol.has_signature()).then(|| symbol.written_type())
    }

    /// A getter without a setter, or a field that is final or const: writers cannot use it.
    pub(crate) fn is_read_only(symbol: &Symbol) -> bool {
        if symbol.is_kind(SymbolKind::Property) {
            !symbol.has_modifier("set")
        } else {
            symbol.has_modifier("final") || symbol.has_modifier("const")
        }
    }
}
