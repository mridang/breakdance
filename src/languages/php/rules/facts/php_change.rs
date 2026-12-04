//! A change as the PHP rules read it: every symbol both snapshots declare, public or not, in
//! qualified-name order, with the checks that several PHP rules share.

use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::{Modifier, SymbolKind, Visibility};

/// The kinds PHP calls class-like: classes, interfaces and traits.
pub(crate) const CLASS_LIKE: [SymbolKind; 3] =
    [SymbolKind::Class, SymbolKind::Interface, SymbolKind::Trait];

/// The kinds a PHP caller can call: methods, functions and constructors.
const CALLABLE: [SymbolKind; 3] = [
    SymbolKind::Method,
    SymbolKind::Function,
    SymbolKind::Constructor,
];

/// A change as the PHP rules read it. PHP compares every symbol that both snapshots declare,
/// whatever its visibility, and reports it where the old snapshot declares it.
#[derive(Clone, Copy)]
pub(crate) struct PhpChange<'a> {
    change: &'a Change,
}

impl<'a> PhpChange<'a> {
    /// The PHP reading of the change.
    pub(crate) fn of(change: &'a Change) -> Self {
        Self { change }
    }

    /// One hit for each detail that `grade` finds on a symbol both snapshots declare, in
    /// qualified-name order and located where the old symbol is declared.
    pub(crate) fn hits<D: IntoIterator<Item = String>>(
        self,
        grade: impl Fn(SymbolPair<'a>) -> D,
    ) -> Vec<Hit> {
        self.change
            .pairs_by_name(|_| true)
            .into_iter()
            .flat_map(|pair| {
                grade(pair)
                    .into_iter()
                    .map(move |d| Hit::about(pair.old, d))
            })
            .collect()
    }

    /// Like `hits`, for the callables reachable from outside their class whose two sides both
    /// have a signature.
    pub(crate) fn callable_hits<D: IntoIterator<Item = String>>(
        self,
        grade: impl Fn(SymbolPair<'a>) -> D,
    ) -> Vec<Hit> {
        self.hits(|pair| {
            let compared = Self::is_reachable_callable(pair.old)
                && pair.old.has_signature()
                && pair.new.has_signature();
            compared.then(|| grade(pair)).into_iter().flatten()
        })
    }

    /// Whether the symbol is a method, function or constructor that is not private.
    pub(crate) fn is_reachable_callable(symbol: &Symbol) -> bool {
        Self::is_any(symbol, &CALLABLE) && Self::is_reachable(symbol)
    }

    /// Whether the symbol has one of the kinds.
    pub(crate) fn is_any(symbol: &Symbol, kinds: &[SymbolKind]) -> bool {
        kinds.iter().any(|&kind| symbol.is_kind(kind))
    }

    /// Whether the symbol is reachable outside its class: anything but private.
    pub(crate) fn is_reachable(symbol: &Symbol) -> bool {
        symbol.visibility() != Some(Visibility::Private)
    }

    /// Whether the symbol has the kind in both snapshots.
    pub(crate) fn stays(pair: SymbolPair<'_>, kind: SymbolKind) -> bool {
        pair.old.is_kind(kind) && pair.new.is_kind(kind)
    }

    /// The type as a message shows it: `no type` when the type text is empty.
    pub(crate) fn label(text: &str) -> &str {
        if text.is_empty() { "no type" } else { text }
    }

    /// Like `hits`, for the symbols that keep the kind and record a type or a value on both
    /// sides, graded on the pair and on the old and the new `(type, value)`.
    pub(crate) fn attribute_hits(
        self,
        kind: SymbolKind,
        grade: impl Fn(SymbolPair<'a>, (&'a str, &'a str), (&'a str, &'a str)) -> Option<String>,
    ) -> Vec<Hit> {
        self.hits(
            |pair| match (Self::attribute(pair.old), Self::attribute(pair.new)) {
                (Some(old), Some(new)) if Self::stays(pair, kind) => grade(pair, old, new),
                _ => None,
            },
        )
    }

    /// The type and value of a symbol that has no signature, an absent one read as empty. A
    /// symbol with neither has nothing to compare.
    fn attribute(symbol: &'a Symbol) -> Option<(&'a str, &'a str)> {
        let recorded = symbol.type_text().is_some() || symbol.value_text().is_some();
        (recorded && !symbol.has_signature())
            .then(|| (symbol.written_type(), symbol.value_text().unwrap_or("")))
    }

    /// A symbol of the kind gains the modifier. The detail is the modifier word.
    pub(crate) fn gained(self, kind: SymbolKind, modifier: Modifier) -> Vec<Hit> {
        self.hits(|pair| {
            (Self::stays(pair, kind) && pair.gained_modifier(modifier.as_str()))
                .then(|| modifier.as_str().to_string())
        })
    }

    /// A symbol changes from one kind to another. The detail is the new kind word.
    pub(crate) fn became(self, from: SymbolKind, to: SymbolKind) -> Vec<Hit> {
        self.hits(|pair| {
            (pair.old.is_kind(from) && pair.new.is_kind(to))
                .then(|| to.as_str().to_ascii_lowercase())
        })
    }

    /// A symbol that `applies` to is newly marked `@internal`.
    pub(crate) fn became_internal(self, applies: impl Fn(SymbolPair<'a>) -> bool) -> Vec<Hit> {
        self.hits(|pair| {
            let marked = !pair.old.is_internal() && pair.new.is_internal();
            (applies(pair) && marked).then(|| "@internal".to_string())
        })
    }

    /// A symbol of the kind becomes less visible. Public to anything else is always reported;
    /// protected to private is not, when the owning class is final.
    pub(crate) fn narrowed(self, kind: SymbolKind) -> Vec<Hit> {
        self.hits(|pair| match (Self::rank(pair.old), Self::rank(pair.new)) {
            (Some(old), Some(new)) if Self::stays(pair, kind) && new < old => match old {
                2 => Some(format!(
                    "public -> {}",
                    pair.new.visibility().map_or("", |v| v.as_str())
                )),
                _ if new == 0 && !self.owner_is_final(pair.old) => {
                    Some("protected -> private".to_string())
                }
                _ => None,
            },
            _ => None,
        })
    }

    /// A symbol of the kind switches between static and instance.
    pub(crate) fn scope_changed(self, kind: SymbolKind) -> Vec<Hit> {
        self.hits(|pair| {
            let statics = (
                pair.old.has_modifier(Modifier::Static.as_str()),
                pair.new.has_modifier(Modifier::Static.as_str()),
            );
            match statics {
                (true, false) if Self::stays(pair, kind) => Some("static -> instance"),
                (false, true) if Self::stays(pair, kind) => Some("instance -> static"),
                _ => None,
            }
            .map(String::from)
        })
    }

    /// Rank of the visibility for narrowing: public 2, protected 1, private 0. Only the three
    /// PHP levels have a rank.
    fn rank(symbol: &Symbol) -> Option<u8> {
        match symbol.visibility() {
            Some(Visibility::Public) => Some(2),
            Some(Visibility::Protected) => Some(1),
            Some(Visibility::Private) => Some(0),
            _ => None,
        }
    }

    /// Whether the class that contains the old symbol is final. A protected member of a final
    /// class is not reachable from outside, so narrowing it to private breaks nobody.
    fn owner_is_final(self, symbol: &Symbol) -> bool {
        self.change
            .old()
            .parent_of(symbol)
            .is_some_and(|owner| owner.has_modifier(Modifier::Final.as_str()))
    }
}
