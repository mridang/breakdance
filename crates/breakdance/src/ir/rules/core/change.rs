//! A change between two snapshots: the old side, the new side, and the symbols they share.

use super::hit::Hit;
use super::key::Key;
use super::param::Param;
use super::side::Side;
use super::symbol::Symbol;
use super::type_param::TypeParam;
use crate::ir::rule::{Origin, Placement, SnapshotPair};
use crate::ir::schema;
use crate::ir::taxonomy::namespace_in;
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// The old and the new snapshot of one comparison.
pub(crate) struct Change {
    old: Side,
    new: Side,
    package: Option<String>,
    language: String,
}

impl Change {
    /// Loads both snapshots of the pair, paired by the key of the language the old one records.
    pub(crate) fn load(conn: &Connection, pair: SnapshotPair) -> Result<Change> {
        let language = schema::snapshot(conn, pair.old)?
            .map(|header| header.language)
            .unwrap_or_default();
        let package = schema::snapshot(conn, pair.new)?
            .map(|header| header.package)
            .filter(|package| !package.is_empty());
        let key: Key = crate::ir::rules::pairing_key(&language);
        Ok(Change {
            old: Side::load(conn, pair.old, key)?,
            new: Side::load(conn, pair.new, key)?,
            package,
            language,
        })
    }

    /// The change from the `old` side to the `new` one, for tests that build their sides.
    #[cfg(test)]
    pub(crate) fn of(old: Side, new: Side) -> Change {
        Change {
            old,
            new,
            package: None,
            language: String::new(),
        }
    }

    /// The same change read as a change of `language`, for tests.
    #[cfg(test)]
    pub(crate) fn in_language(self, language: &str) -> Change {
        Change {
            language: language.into(),
            ..self
        }
    }

    /// The package of the new snapshot. A Python snapshot with several roots names none, so there
    /// the package is the symbol's own root. A Dart snapshot can hold several packages, so there
    /// it is the package the symbol's id names, as in `package:pkg/lib.dart#f`.
    pub(crate) fn package(&self, qualified: &str) -> Option<String> {
        if self.language == "dart" {
            let named = qualified
                .strip_prefix("package:")
                .and_then(|rest| rest.split('/').next());
            if let Some(name) = named.filter(|name| !name.is_empty()) {
                return Some(name.to_string());
            }
        }
        self.package.clone().or_else(|| {
            let root = qualified.split('.').next().unwrap_or(qualified);
            (self.language == "python" && !root.is_empty()).then(|| root.to_string())
        })
    }

    /// The symbol with this name, in the new snapshot or else the old one.
    fn either(&self, qualified: &str) -> Option<&Symbol> {
        self.new.get(qualified).or_else(|| self.old.get(qualified))
    }

    /// Whether the named symbol is a namespace, such as a package or module.
    pub(crate) fn is_namespace(&self, qualified: &str) -> bool {
        self.either(qualified)
            .is_some_and(|symbol| symbol.is_kind(SymbolKind::Package))
    }

    /// The nearest module that encloses a Ruby symbol. The owner of a member is not its namespace
    /// even when it is a module, so a report names the member with its owner, as `Util#run`.
    fn enclosing_module(&self, symbol: &Symbol) -> Option<String> {
        let member = !(symbol.is_kind(SymbolKind::Class) || symbol.is_kind(SymbolKind::Mixin));
        std::iter::successors(symbol.parent(), |name| self.either(name)?.parent())
            .take(self.depth_limit())
            .skip(usize::from(member))
            .find(|name| {
                self.either(name)
                    .is_some_and(|found| found.source_kind() == "mixin")
            })
            .map(str::to_string)
    }

    /// The namespace of the named symbol: the nearest enclosing package or module, or else what
    /// stands before the last separator of its outermost enclosing symbol's name.
    pub(crate) fn namespace(&self, qualified: &str) -> Option<String> {
        let mut current = self.either(qualified)?;
        if self.language == "ruby" {
            return self.enclosing_module(current);
        }
        for _ in 0..self.depth_limit() {
            if current.is_kind(SymbolKind::Package) {
                return Some(current.qualified().to_string());
            }
            match current.parent().and_then(|parent| self.either(parent)) {
                Some(parent) => current = parent,
                None => break,
            }
        }
        namespace_in(&self.language, current.qualified())
    }

    /// The language of the snapshots, as the old one records it.
    pub(crate) fn language(&self) -> &str {
        &self.language
    }

    /// The snapshot before the change.
    pub(crate) fn old(&self) -> &Side {
        &self.old
    }

    /// The snapshot after the change. Named for the side it returns, not a constructor.
    #[allow(clippy::new_ret_no_self, clippy::wrong_self_convention)]
    pub(crate) fn new(&self) -> &Side {
        &self.new
    }

    /// Every public symbol that exists in both snapshots, paired by qualified name and its key.
    pub(crate) fn public_pairs(&self) -> Vec<SymbolPair<'_>> {
        self.old
            .symbols()
            .iter()
            .filter(|o| self.old.is_public(o.qualified()) && self.new.is_public(o.qualified()))
            .filter_map(|o| {
                self.new
                    .get(o.qualified())
                    .map(|n| SymbolPair { old: o, new: n })
            })
            .collect()
    }

    /// The public pairs whose old symbol has one of these source kinds.
    pub(crate) fn pairs(&self, kinds: &[&str]) -> Vec<SymbolPair<'_>> {
        self.public_pairs()
            .into_iter()
            .filter(|pair| kinds.contains(&pair.old.source_kind()))
            .collect()
    }

    /// The public symbols of the new snapshot, of one of these source kinds, that the old
    /// snapshot does not declare.
    pub(crate) fn added(&self, kinds: &[&str]) -> Vec<&Symbol> {
        self.new
            .public_symbols()
            .filter(|s| kinds.contains(&s.source_kind()) && !self.old.declares(s.qualified()))
            .collect()
    }

    /// The members the new snapshot declares, and the old one does not, inside a container that
    /// is public on both sides and whose old source kind is one of `containers`.
    pub(crate) fn added_members(&self, containers: &[&str]) -> Vec<Member<'_>> {
        let by_name: HashMap<String, SymbolPair<'_>> = self
            .pairs(containers)
            .into_iter()
            .map(|pair| (self.new.key_of(pair.new.qualified()).into_owned(), pair))
            .collect();
        self.new
            .symbols()
            .iter()
            .filter_map(|symbol| {
                let parent = self.new.key_of(symbol.parent()?);
                let container = *by_name.get(parent.as_ref())?;
                Some(Member { container, symbol })
            })
            .filter(|member| !self.old.declares(member.symbol.qualified()))
            .collect()
    }

    /// Every old symbol that `keep` accepts and that the new snapshot still declares, paired by
    /// qualified name and in qualified-name order.
    pub(crate) fn pairs_by_name(&self, keep: impl Fn(&Symbol) -> bool) -> Vec<SymbolPair<'_>> {
        self.old
            .symbols_by_name()
            .into_iter()
            .filter(|o| keep(o))
            .filter_map(|o| {
                self.new
                    .get(o.qualified())
                    .map(|n| SymbolPair { old: o, new: n })
            })
            .collect()
    }

    /// Every symbol that is public in both snapshots, paired by qualified name and in
    /// qualified-name order.
    pub(crate) fn public_pairs_by_name(&self) -> Vec<SymbolPair<'_>> {
        self.pairs_by_name(|o| self.old.is_public(o.qualified()))
            .into_iter()
            .filter(|pair| self.new.is_public(pair.new.qualified()))
            .collect()
    }

    /// Every public symbol of the old snapshot that is not public API in the new one, because it
    /// is gone or no longer public, in qualified-name order.
    pub(crate) fn unpublished_by_name(&self) -> Vec<&Symbol> {
        self.old
            .symbols_by_name()
            .into_iter()
            .filter(|o| self.old.is_public(o.qualified()) && !self.new.is_public(o.qualified()))
            .collect()
    }

    /// Every old symbol that the new snapshot no longer declares, in qualified-name order.
    pub(crate) fn removed_by_name(&self) -> Vec<&Symbol> {
        self.old
            .symbols_by_name()
            .into_iter()
            .filter(|o| !self.new.declares(o.qualified()))
            .collect()
    }

    /// Where the named symbol is declared, in which snapshot and how precisely. A symbol the new
    /// snapshot declares is placed there, and else where the old snapshot declared it. A symbol
    /// only the old snapshot declares is placed there, and never at the new snapshot, whose
    /// ancestor is not where the symbol was. None when none of them has a location.
    pub(crate) fn locate(&self, qualified: &str) -> Option<Placement> {
        if self.new.declares(qualified) {
            self.locate_on(Origin::Head, qualified).or_else(|| {
                let (file, line) = self.old.located(qualified)?;
                Some(Placement::new(file, line, Origin::Base))
            })
        } else {
            self.locate_on(Origin::Base, qualified)
        }
    }

    /// Where one snapshot places the named symbol, read from that snapshot alone: at its own file
    /// and line; at its own file and the line of the type that encloses it in that file; at its
    /// own file alone; or, with no file of its own, where its nearest located ancestor is placed.
    /// A Python symbol with no file is placed only at a type, never at a module or package.
    pub(crate) fn locate_on(&self, origin: Origin, qualified: &str) -> Option<Placement> {
        let side = match origin {
            Origin::Head => &self.new,
            Origin::Base => &self.old,
        };
        self.within(side, origin, qualified, self.depth_limit())
    }

    /// Where `side` places the named symbol, climbing at most `steps` parents.
    fn within(
        &self,
        side: &Side,
        origin: Origin,
        qualified: &str,
        steps: usize,
    ) -> Option<Placement> {
        match side.located(qualified) {
            Some((file, Some(line))) => Some(Placement::new(file, Some(line), origin)),
            Some((file, None)) => Some(match Self::enclosing_line(side, qualified, &file, steps) {
                Some(line) => Placement::new(file, Some(line), origin).enclosing(),
                None => Placement::new(file, None, origin),
            }),
            None => {
                let parent = side.get(qualified)?.parent()?;
                if steps == 0 || (self.language == "python" && !Self::is_type(side, parent)) {
                    return None;
                }
                Some(self.within(side, origin, parent, steps - 1)?.enclosing())
            }
        }
    }

    /// The line of the nearest type that encloses the named symbol and is declared, with a line,
    /// in `file`. The walk ends at a module, namespace or package, whose line is not a type's.
    fn enclosing_line(side: &Side, qualified: &str, file: &str, steps: usize) -> Option<i64> {
        let parents = std::iter::successors(side.get(qualified)?.parent(), |name| {
            side.get(name)?.parent()
        });
        parents
            .take(steps)
            .take_while(|name| !side.get(name).is_some_and(Self::is_scope))
            .find_map(|name| match side.located(name) {
                Some((found, Some(line))) if found == file => Some(line),
                _ => None,
            })
    }

    /// Whether the symbol is a module, namespace or package rather than a type or a member.
    fn is_scope(symbol: &Symbol) -> bool {
        [
            SymbolKind::Package,
            SymbolKind::Module,
            SymbolKind::Namespace,
        ]
        .into_iter()
        .any(|kind| symbol.is_kind(kind))
    }

    /// Whether `side` declares the named symbol as a class or another type that holds members.
    fn is_type(side: &Side, qualified: &str) -> bool {
        const TYPES: &[SymbolKind] = &[
            SymbolKind::Class,
            SymbolKind::Interface,
            SymbolKind::Trait,
            SymbolKind::Protocol,
            SymbolKind::Struct,
            SymbolKind::Enum,
            SymbolKind::Union,
        ];
        side.get(qualified)
            .is_some_and(|symbol| TYPES.iter().any(|kind| symbol.is_kind(*kind)))
    }

    /// The most parents an ancestor walk climbs: one per symbol of both snapshots, so a cycle of
    /// parents ends the walk.
    fn depth_limit(&self) -> usize {
        self.old.symbols().len() + self.new.symbols().len()
    }

    /// Every new symbol that the old snapshot did not declare, in qualified-name order.
    pub(crate) fn added_by_name(&self) -> Vec<&Symbol> {
        self.new
            .symbols_by_name()
            .into_iter()
            .filter(|n| !self.old.declares(n.qualified()))
            .collect()
    }
}

/// A member symbol of the new snapshot, with the container pair it belongs to.
pub(crate) struct Member<'a> {
    /// The container, as it was and as it is.
    pub(crate) container: SymbolPair<'a>,
    /// The member, in the new snapshot.
    pub(crate) symbol: &'a Symbol,
}

impl Member<'_> {
    /// A hit that names the container, located at the member, whose detail is the member's name.
    pub(crate) fn hit(&self) -> Hit {
        Hit::about(self.container.new, self.symbol.name().to_string())
            .located_at(self.symbol)
            .member(self.symbol)
    }
}

/// One symbol as it was in the old snapshot and as it is in the new one.
#[derive(Clone, Copy)]
pub(crate) struct SymbolPair<'a> {
    /// The symbol in the old snapshot.
    pub(crate) old: &'a Symbol,
    /// The symbol in the new snapshot.
    pub(crate) new: &'a Symbol,
}

impl<'a> SymbolPair<'a> {
    /// Whether the two symbols have different source kinds, such as function and struct.
    pub(crate) fn source_kind_changed(self) -> bool {
        self.old.source_kind() != self.new.source_kind()
    }

    /// Whether the two symbols have the same source kind.
    pub(crate) fn same_source_kind(self) -> bool {
        self.old.source_kind() == self.new.source_kind()
    }

    /// The source kinds as `old -> new`.
    pub(crate) fn kind_transition(self) -> String {
        format!("{} -> {}", self.old.source_kind(), self.new.source_kind())
    }

    /// Whether the declared type differs between the two symbols.
    pub(crate) fn type_changed(self) -> bool {
        self.old.type_text() != self.new.type_text()
    }

    /// Whether the old symbol was a type alias and the new one is a defined type.
    pub(crate) fn alias_became_defined(self) -> bool {
        self.old.is_alias() && !self.new.is_alias()
    }

    /// The type change as text: a defined type when an alias became one, else `old -> new`.
    pub(crate) fn type_transition(self) -> String {
        if self.alias_became_defined() {
            format!(
                "alias of {} -> defined type {}",
                self.old.written_type(),
                self.new.written_type()
            )
        } else {
            format!("{} -> {}", self.old.written_type(), self.new.written_type())
        }
    }

    /// Whether both symbols record a value and the values differ.
    pub(crate) fn value_changed(self) -> bool {
        matches!((self.old.value(), self.new.value()), (Some(o), Some(n)) if o != n)
    }

    /// The constant values as `old -> new`, an empty string standing in for a missing value.
    pub(crate) fn value_transition(self) -> String {
        format!(
            "{} -> {}",
            self.old.value().unwrap_or(""),
            self.new.value().unwrap_or("")
        )
    }

    /// The return type change as `(old, new)`, the new one `(none)` when the new symbol has none.
    /// Returns nothing when the old symbol had no return type or the return type did not change.
    pub(crate) fn return_transition(self) -> Option<(&'a str, &'a str)> {
        let before = self.old.returns()?;
        match self.new.returns() {
            Some(after) if after != before => Some((before, after)),
            None => Some((before, "(none)")),
            Some(_) => None,
        }
    }

    /// Whether the new symbol carries the modifier keyword and the old one did not.
    pub(crate) fn gained_modifier(self, word: &str) -> bool {
        !self.old.has_modifier(word) && self.new.has_modifier(word)
    }

    /// Whether the old symbol carried the modifier keyword and the new one does not.
    pub(crate) fn lost_modifier(self, word: &str) -> bool {
        self.old.has_modifier(word) && !self.new.has_modifier(word)
    }

    /// The modifier keywords the symbol lost, then the ones it gained, each sorted.
    pub(crate) fn changed_modifiers(self) -> Vec<&'a str> {
        let (old, new) = (self.old.shape(), self.new.shape());
        let lost = old.modifiers().iter().filter(|w| !new.has_modifier(w));
        let gained = new.modifiers().iter().filter(|w| !old.has_modifier(w));
        lost.chain(gained).map(String::as_str).collect()
    }

    /// Whether the symbol was not deprecated and is deprecated now.
    pub(crate) fn newly_deprecated(self) -> bool {
        !self.old.is_deprecated() && self.new.is_deprecated()
    }

    /// The types the new symbol relates to through `relation` that the old one did not, in
    /// position order. Two types are the same when `key` gives the same text for both.
    pub(crate) fn gained_relations(self, relation: &str, key: fn(&str) -> &str) -> Vec<&'a str> {
        Self::missing_relations(self.new, self.old, relation, key)
    }

    /// The types the old symbol related to through `relation` that the new one no longer does,
    /// in position order. Two types are the same when `key` gives the same text for both.
    pub(crate) fn lost_relations(self, relation: &str, key: fn(&str) -> &str) -> Vec<&'a str> {
        Self::missing_relations(self.old, self.new, relation, key)
    }

    /// The types `from` relates to through `relation` that `other` does not, compared by `key`.
    fn missing_relations(
        from: &'a Symbol,
        other: &'a Symbol,
        relation: &str,
        key: fn(&str) -> &str,
    ) -> Vec<&'a str> {
        let kept: HashSet<&str> = other
            .shape()
            .related(relation)
            .into_iter()
            .map(key)
            .collect();
        from.shape()
            .related(relation)
            .into_iter()
            .filter(|text| !kept.contains(key(text)))
            .collect()
    }

    /// The written supertypes of the old symbol, under any relation, that the new symbol no longer
    /// lists under any relation, sorted and without duplicates.
    pub(crate) fn lost_supertypes(self) -> BTreeSet<&'a str> {
        let kept: HashSet<&str> = Self::supertype_texts(self.new).collect();
        Self::supertype_texts(self.old)
            .filter(|text| !kept.contains(text))
            .collect()
    }

    /// The written type of every supertype of `symbol`, whatever its relation.
    fn supertype_texts(symbol: &'a Symbol) -> impl Iterator<Item = &'a str> {
        symbol
            .shape()
            .supertypes()
            .iter()
            .map(|(_, text)| text.as_str())
    }

    /// Each bound the new symbol adds to a type parameter that the old symbol declares under the
    /// same name, as `(parameter name, bound)`, sorted by name and then by bound. Positions are
    /// not compared, so a reordered or added type parameter does not hide a new bound.
    pub(crate) fn gained_bounds_by_name(self) -> Vec<(&'a str, &'a str)> {
        let before = Self::type_params_by_name(self.old);
        Self::type_params_by_name(self.new)
            .into_iter()
            .filter_map(|(name, after)| Some((name, after, *before.get(name)?)))
            .flat_map(|(name, after, before)| {
                let had: BTreeSet<&str> = before.bounds().iter().map(String::as_str).collect();
                let has: BTreeSet<&str> = after.bounds().iter().map(String::as_str).collect();
                has.into_iter()
                    .filter(move |bound| !had.contains(bound))
                    .map(move |bound| (name, bound))
            })
            .collect()
    }

    /// The type parameters of `symbol` by name; of two with the same name, the later one.
    fn type_params_by_name(symbol: &'a Symbol) -> BTreeMap<&'a str, &'a TypeParam> {
        symbol
            .shape()
            .type_params()
            .iter()
            .map(|param| (param.name(), param))
            .collect()
    }

    /// Whether exactly one of the two symbols carries the modifier keyword.
    pub(crate) fn toggled_modifier(self, word: &str) -> bool {
        self.old.has_modifier(word) != self.new.has_modifier(word)
    }

    /// Whether both symbols have a signature and their return types differ.
    pub(crate) fn returns_differ(self) -> bool {
        self.old.has_signature()
            && self.new.has_signature()
            && self.old.returns() != self.new.returns()
    }

    /// Whether the supertypes of the two symbols differ.
    pub(crate) fn supertypes_changed(self) -> bool {
        self.old.shape().supertypes() != self.new.shape().supertypes()
    }

    /// The new type parameters that gained a bound, each matched by position to an old one of the
    /// same name. Nothing is returned when the number of type parameters changed.
    pub(crate) fn added_bounds(self) -> Vec<&'a TypeParam> {
        let (before, after) = (
            self.old.shape().type_params(),
            self.new.shape().type_params(),
        );
        if before.len() != after.len() {
            return Vec::new();
        }
        before
            .iter()
            .zip(after)
            .filter(|(b, a)| b.name() == a.name() && a.gained_bound_over(b))
            .map(|(_, a)| a)
            .collect()
    }

    /// Each old parameter, in order, with the new parameter of the same name when there is one.
    pub(crate) fn params_from_old(self) -> Vec<(&'a Param, Option<&'a Param>)> {
        self.old
            .params()
            .iter()
            .map(|b| (b, self.new.param_named(b.name())))
            .collect()
    }

    /// Each new parameter, in order, with the old parameter of the same name when there is one.
    pub(crate) fn params_from_new(self) -> Vec<(Option<&'a Param>, &'a Param)> {
        self.new
            .params()
            .iter()
            .map(|a| (self.old.param_named(a.name()), a))
            .collect()
    }
}

#[cfg(test)]
#[path = "change.test.rs"]
mod tests;
