//! A change as the Swift rules read it: the public API of both snapshots, paired by qualified
//! name and visited in qualified-name order.

use super::member::Member;
use super::pair::SwiftPair;
use super::param::ParamPair;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::SymbolKind;
use crate::languages::swift::convert::OVERLOAD_MARK;

/// The Swift reading of a change. A symbol is public API when it is public and every ancestor is
/// public too, which is what SwiftPM's diagnose counts.
pub(crate) trait SwiftChange {
    /// The public pairs by qualified name, plus each old callable that a defaulted addition renamed
    /// paired with its successor (see [`successor_of`]), in qualified-name order.
    fn pairs_with_successors(&self) -> Vec<SymbolPair<'_>>;

    /// The public symbols of the old snapshot that are gone, leaving out each old callable that a
    /// successor takes over.
    fn unpublished_without_successors(&self) -> Vec<&Symbol>;

    /// The hits `found` gives for each symbol that is public API on both sides.
    fn pair_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit>;

    /// Like `pair_hits`, for the pairs whose new symbol is callable.
    fn callable_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit>;

    /// The hit `changed` gives for each public pair, when it gives one.
    fn changed(&self, changed: impl Fn(SymbolPair<'_>) -> Option<Hit>) -> Vec<Hit>;

    /// The hit `found` gives for each parameter matched by position and name on a public pair.
    fn param_hits<'a>(&'a self, found: impl Fn(ParamPair<'a>) -> Option<Hit>) -> Vec<Hit>;

    /// A hit at each new public symbol that `keep` accepts, that the old snapshot did not declare
    /// at all, and whose parent is public API of the `container` kind on both sides.
    fn added_to(&self, container: SymbolKind, keep: impl Fn(&Symbol) -> bool) -> Vec<Hit>;

    /// Whether the named symbol is public API of this kind on both sides.
    fn is_kind_on_both(&self, qualified: &str, kind: SymbolKind) -> bool;

    /// Whether the new symbol is a typealias that names a public type of the kind the old symbol
    /// had, so the old name keeps working as that type.
    fn is_kept_as_alias(&self, pair: SymbolPair<'_>) -> bool;

    /// Whether a case of the enum gained an associated value, so the old case is gone and a case of
    /// the same name that carries values stands where it was.
    fn gained_payload(&self, enumeration: &Symbol) -> bool;
}

impl SwiftChange for Change {
    fn pairs_with_successors(&self) -> Vec<SymbolPair<'_>> {
        let successors = self
            .base()
            .symbols_by_name()
            .into_iter()
            .filter(|old| self.base().is_public(old.qualified()))
            .filter_map(|old| {
                Some(SymbolPair {
                    old,
                    new: successor_of(self, old)?,
                })
            });
        let overloads = self
            .base()
            .symbols_by_name()
            .into_iter()
            .filter(|old| self.base().is_public(old.qualified()))
            .filter(|old| !self.head().is_public(old.qualified()))
            .filter_map(|old| {
                let new = overload_counterpart(self.head(), old)?;
                Some(SymbolPair { old, new })
            });
        let mut pairs: Vec<SymbolPair<'_>> = self
            .public_pairs_by_name()
            .into_iter()
            .filter(|pair| !is_replaced_by_inherited(pair))
            .chain(overloads)
            .chain(successors)
            .collect();
        pairs.sort_by(|a, b| a.old.qualified().cmp(b.old.qualified()));
        pairs
    }

    fn unpublished_without_successors(&self) -> Vec<&Symbol> {
        let replaced = self
            .public_pairs_by_name()
            .into_iter()
            .filter(is_replaced_by_inherited)
            .map(|pair| pair.old);
        let mut gone: Vec<&Symbol> = self
            .unpublished_by_name()
            .into_iter()
            .filter(|old| !old.is_synthesized())
            .filter(|old| !goes_with_its_type(self, old))
            .filter(|old| !moved_to_alias_target(self, old))
            .filter(|old| successor_of(self, old).is_none())
            .filter(|old| overload_counterpart(self.head(), old).is_none())
            .chain(replaced)
            .collect();
        gone.sort_by(|a, b| a.qualified().cmp(b.qualified()));
        gone
    }

    fn pair_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        self.pairs_with_successors()
            .into_iter()
            .flat_map(found)
            .collect()
    }

    fn callable_hits<'a, H: IntoIterator<Item = Hit>>(
        &'a self,
        found: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        self.pair_hits(|pair| {
            pair.new
                .is_callable()
                .then(|| found(pair))
                .into_iter()
                .flatten()
        })
    }

    fn changed(&self, changed: impl Fn(SymbolPair<'_>) -> Option<Hit>) -> Vec<Hit> {
        self.pair_hits(changed)
    }

    fn param_hits<'a>(&'a self, found: impl Fn(ParamPair<'a>) -> Option<Hit>) -> Vec<Hit> {
        self.pair_hits(|pair| {
            pair.matched_params()
                .into_iter()
                .filter_map(&found)
                .collect::<Vec<_>>()
        })
    }

    fn added_to(&self, container: SymbolKind, keep: impl Fn(&Symbol) -> bool) -> Vec<Hit> {
        self.added_by_name()
            .into_iter()
            .filter(|s| self.head().is_public(s.qualified()) && keep(s))
            .filter(|s| overload_counterpart(self.base(), s).is_none())
            .filter(|s| !replaces_removed_case(self, s))
            .filter(|s| {
                s.parent()
                    .is_some_and(|parent| self.is_kind_on_both(parent, container))
            })
            .map(Hit::at)
            .collect()
    }

    fn is_kind_on_both(&self, qualified: &str, kind: SymbolKind) -> bool {
        [self.base(), self.head()].into_iter().all(|side| {
            side.is_public(qualified) && side.get(qualified).is_some_and(|s| s.is_kind(kind))
        })
    }

    fn gained_payload(&self, enumeration: &Symbol) -> bool {
        self.added_by_name().into_iter().any(|case| {
            case.parent() == Some(enumeration.qualified()) && replaces_removed_case(self, case)
        })
    }

    fn is_kept_as_alias(&self, pair: SymbolPair<'_>) -> bool {
        pair.new.is_kind(SymbolKind::TypeAlias)
            && alias_target(self.head(), pair.new)
                .is_some_and(|target| target.display_kind() == pair.old.display_kind())
    }
}

/// Whether the new symbol is an enum case that carries values and takes the place of a public case
/// of the same name that had none: DocC names it `a(_:)` where the old one was `a`.
fn replaces_removed_case(change: &Change, new: &Symbol) -> bool {
    let Some((name, _)) = new.qualified().split_once('(') else {
        return false;
    };
    new.is_kind(SymbolKind::EnumMember)
        && change.base().is_public(name)
        && !change.head().is_public(name)
}

/// Whether the old symbol is a constructor of a type that is gone too: the removal of the type is
/// the one finding, as the constructor goes with it.
fn goes_with_its_type(change: &Change, old: &Symbol) -> bool {
    old.is_kind(SymbolKind::Constructor)
        && old.parent().is_some_and(|parent| {
            change.base().is_public(parent) && !change.head().is_public(parent)
        })
}

/// Whether the old member is declared again, under the same path, on the type that a typealias now
/// standing in the place of its old container names: the old name still reaches it.
fn moved_to_alias_target(change: &Change, old: &Symbol) -> bool {
    let Some(parent) = old.parent() else {
        return false;
    };
    let Some(target) = change
        .head()
        .get(parent)
        .and_then(|alias| alias_target(change.head(), alias))
    else {
        return false;
    };
    let member = old.qualified().strip_prefix(parent).unwrap_or_default();
    let moved = format!("{}{member}", target.qualified());
    change.head().is_public(&moved)
}

/// The public type that a non-generic typealias names, when the alias writes only a type name.
fn alias_target<'a>(side: &'a Side, alias: &Symbol) -> Option<&'a Symbol> {
    let written = alias.type_text()?;
    let plain = written
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '.');
    let module = alias.qualified().split('.').next().unwrap_or_default();
    (plain && alias.is_kind(SymbolKind::TypeAlias))
        .then(|| {
            [written.to_string(), format!("{module}.{written}")]
                .iter()
                .find(|name| side.is_public(name))
                .and_then(|name| side.get(name))
        })
        .flatten()
}

/// Whether a declared old callable shares its name with a member the new type only inherits, and
/// the parameter types differ. DocC names an operator overload and the protocol's own operator by
/// one path, so `static func >= (lhs: V, rhs: String)` and the inherited `>= (lhs: Self, rhs: Self)`
/// meet in one pair. Removing the overload leaves the inherited operator, which is a different
/// callable, so it is a removal and not a change of parameter types. `Self` stands for the type
/// that inherits the member.
/// The overload of `symbol` on the other side: the public callable that shares its name up to the
/// overload mark and writes the same parameter types. A function that is overloaded on one side
/// only has the mark there alone, so the names differ although it is the same function.
fn overload_counterpart<'a>(side: &'a Side, symbol: &Symbol) -> Option<&'a Symbol> {
    if !symbol.is_callable() || side.declares(symbol.qualified()) {
        return None;
    }
    let base = overload_base(symbol.qualified());
    let types = written_types(symbol);
    side.symbols().iter().find(|other| {
        other.is_callable()
            && other.qualified().starts_with(base)
            && overload_base(other.qualified()) == base
            && side.is_public(other.qualified())
            && written_types(other) == types
    })
}

/// The qualified name without the mark and the parameter types that tell an overload apart.
fn overload_base(qualified: &str) -> &str {
    qualified
        .split_once(OVERLOAD_MARK)
        .map_or(qualified, |(base, _)| base)
}

/// The parameter types of a callable as written, in order.
fn written_types(symbol: &Symbol) -> Vec<&str> {
    symbol.params().iter().map(Param::written_type).collect()
}

fn is_replaced_by_inherited(pair: &SymbolPair<'_>) -> bool {
    let (old, new) = (pair.old, pair.new);
    if old.is_synthesized() || !new.is_synthesized() || !old.is_callable() {
        return false;
    }
    let owner = new
        .parent()
        .and_then(|parent| parent.rsplit('.').next())
        .unwrap_or("");
    let written = |param: &Param| param.written_type().replace("Self", owner);
    let (before, after) = (old.params(), new.params());
    before.len() != after.len()
        || before
            .iter()
            .zip(after)
            .any(|(was, now)| written(was) != written(now))
}

/// The new callable that takes over a public old callable whose qualified name is gone. Swift names
/// a method by its argument labels, so `stop(down:)` becomes `stop(down:removeOrphans:)` when a
/// parameter with a default is added: every existing call still compiles. The successor is the one
/// callable of the same container and base name whose labels are the old labels followed by more,
/// with every extra parameter defaulted. A protocol requirement is never taken over, because its
/// conformers must change. An `open` member, or a member of an `open` class, is never taken over,
/// because a subclass may override the old signature. When several callables match, none is taken,
/// so the removal stays.
fn successor_of<'a>(change: &'a Change, old: &Symbol) -> Option<&'a Symbol> {
    let container = old.parent().and_then(|parent| change.base().get(parent));
    let is_protocol_member = container.is_some_and(Symbol::is_interface);
    let is_overridable = old.is_open() || container.is_some_and(Symbol::is_open);
    if !old.is_callable()
        || is_protocol_member
        || is_overridable
        || change.head().declares(old.qualified())
        || !change.base().is_public(old.qualified())
    {
        return None;
    }
    let labels = old.labels()?;
    let mut takers = change.head().symbols().iter().filter(|new| {
        new.is_callable()
            && new.name() == old.name()
            && new.parent() == old.parent()
            && !change.base().declares(new.qualified())
            && change.head().is_public(new.qualified())
            && extends_with_defaults(&labels, new)
    });
    let taker = takers.next()?;
    takers.next().is_none().then_some(taker)
}

/// Whether the callable has the labels `old` followed by more, and every parameter after them has a
/// default value, so a caller written for `old` still compiles.
fn extends_with_defaults(old: &[String], new: &Symbol) -> bool {
    new.labels()
        .is_some_and(|labels| labels.len() > old.len() && labels.starts_with(old))
        && new
            .params()
            .iter()
            .skip(old.len())
            .all(|param: &Param| param.is_optional())
}

#[cfg(test)]
#[path = "api.test.rs"]
mod tests;
