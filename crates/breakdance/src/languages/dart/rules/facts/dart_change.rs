//! A change as the Dart rules read it: the symbols public on both sides, the class hierarchy
//! both snapshots span, and the checks that several Dart rules share.

use super::hierarchy::Hierarchy;
use super::type_change::TypeChange;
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

    /// Whether a member the old snapshot had on a class is still provided to it in the new
    /// snapshot by one of its supertypes, such as a mixin the class now applies. The new class
    /// page lists such a member as inherited, so the new snapshot holds it on the supertype.
    pub(crate) fn provided_by_supertype(change: &Change, member: &Symbol) -> bool {
        let new = change.new();
        let Some(owner) = change.old().parent_of(member) else {
            return false;
        };
        let mut pending: Vec<String> = vec![owner.name().to_string()];
        let mut seen: Vec<String> = Vec::new();
        while let Some(name) = pending.pop() {
            if seen.contains(&name) {
                continue;
            }
            let classes = new.symbols().iter().filter(|s| s.name() == name);
            for class in classes.filter(|s| new.parent_of(s).is_none()) {
                let provides = new.symbols().iter().any(|s| {
                    s.name() == member.name() && new.parent_of(s).is_some_and(|p| p.name() == name)
                }) && name != owner.name();
                if provides {
                    return true;
                }
                pending.extend(
                    class
                        .shape()
                        .supertypes()
                        .iter()
                        .map(|(_, text)| super::type_change::TypeText::simple_name(text)),
                );
            }
            seen.push(name);
        }
        false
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

    /// The hits `grade` builds on each shared pair, sorted and never repeated. A grade returns the
    /// hits about the new symbol, each carrying the facts of its finding.
    pub(crate) fn facts_of<I: IntoIterator<Item = Hit>>(
        &self,
        grade: impl Fn(SymbolPair<'a>) -> I,
    ) -> Vec<Hit> {
        Hit::distinct(self.shared().into_iter().flat_map(grade).collect())
    }

    /// Like `facts_of`, for every old and new parameter of a shared pair that `grade` reports on.
    pub(crate) fn param_facts(
        &self,
        grade: impl Fn(SymbolPair<'a>, &Param, &Param) -> Option<Hit>,
    ) -> Vec<Hit> {
        self.facts_of(|pair| {
            pair.old
                .params()
                .iter()
                .flat_map(|o| {
                    pair.new
                        .params()
                        .iter()
                        .filter_map(|n| grade(pair, o, n))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        })
    }

    /// A shared symbol of the kind, when one is given, that gains the modifier word. The detail
    /// is `detail`.
    pub(crate) fn gained(&self, kind: Option<SymbolKind>, word: &str, detail: &str) -> Vec<Hit> {
        self.facts_of(|pair| {
            let kept = kind.is_none_or(|kind| pair.new.is_kind(kind));
            (kept && pair.gained_modifier(word))
                .then(|| Hit::about(pair.new, detail.to_string()).modifier(word))
        })
    }

    /// Whether a type the old symbol was `on`, an extension's target or a mixin's constraint, is
    /// still accepted: the new symbol is on the same text, or on a type that the old one is a
    /// subtype of, so everything the old one applied to it still applies to.
    pub(crate) fn on_kept(pair: SymbolPair<'_>, old: &str, hierarchy: &Hierarchy) -> bool {
        let supertypes = pair.new.shape().supertypes().iter();
        let mut targets = supertypes.filter(|(relation, _)| relation == "on");
        targets.any(|(_, new)| {
            let grade = TypeChange::new(old, new, hierarchy);
            old == new || (!grade.is_undecided() && grade.accepted_as_argument())
        })
    }

    /// The written type of a symbol without a signature that records a type or a value: a
    /// field, property or constant. An absent type reads as empty.
    pub(crate) fn attribute_type(symbol: &Symbol) -> Option<&str> {
        let recorded = symbol.type_text().is_some() || symbol.value_text().is_some();
        (recorded && !symbol.has_signature()).then(|| symbol.written_type())
    }

    /// Whether the symbol is an extension type, which the reader marks as `dartKind`. The
    /// attribute is stored as the JSON text of its value.
    pub(crate) fn is_extension_type(symbol: &Symbol) -> bool {
        let kind = symbol.shape().attribute("ext.dartKind");
        kind.map(|text| text.trim_matches('"')) == Some("extension_type")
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
