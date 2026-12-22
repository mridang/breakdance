//! A change as the Ruby rules read it: every symbol both snapshots declare, public or not, in
//! qualified-name order, reported about the old symbol and located at the new one; and the members
//! that went away or moved between the instance and the singleton scope.

use super::member::{CALLABLE, MEMBERS, Member};
use super::params::Takes;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::{ParamKind, SymbolKind};

/// Longest superclass chain followed when looking for an inherited method.
const MAX_ANCESTORS: usize = 64;

/// Each exception class of Ruby core with its superclass. No documentation tool writes a page for
/// them, so the hierarchy cannot be read from the pages.
const CORE_EXCEPTIONS: &[(&str, &str)] = &[
    ("NoMemoryError", "Exception"),
    ("ScriptError", "Exception"),
    ("LoadError", "ScriptError"),
    ("NotImplementedError", "ScriptError"),
    ("SyntaxError", "ScriptError"),
    ("SecurityError", "Exception"),
    ("SignalException", "Exception"),
    ("Interrupt", "SignalException"),
    ("SystemExit", "Exception"),
    ("SystemStackError", "Exception"),
    ("StandardError", "Exception"),
    ("ArgumentError", "StandardError"),
    ("UncaughtThrowError", "ArgumentError"),
    ("EncodingError", "StandardError"),
    ("FiberError", "StandardError"),
    ("IOError", "StandardError"),
    ("EOFError", "IOError"),
    ("IndexError", "StandardError"),
    ("KeyError", "IndexError"),
    ("StopIteration", "IndexError"),
    ("ClosedQueueError", "StopIteration"),
    ("LocalJumpError", "StandardError"),
    ("NameError", "StandardError"),
    ("NoMethodError", "NameError"),
    ("NoMatchingPatternError", "StandardError"),
    ("NoMatchingPatternKeyError", "NoMatchingPatternError"),
    ("RangeError", "StandardError"),
    ("FloatDomainError", "RangeError"),
    ("RegexpError", "StandardError"),
    ("RuntimeError", "StandardError"),
    ("FrozenError", "RuntimeError"),
    ("SystemCallError", "StandardError"),
    ("ThreadError", "StandardError"),
    ("TypeError", "StandardError"),
    ("ZeroDivisionError", "StandardError"),
];

/// A change as the Ruby rules read it.
#[derive(Clone, Copy)]
pub(crate) struct RubyChange<'a> {
    change: &'a Change,
}

impl<'a> RubyChange<'a> {
    /// The Ruby reading of the change.
    pub(crate) fn of(change: &'a Change) -> Self {
        Self { change }
    }

    /// The hits `grade` finds on each symbol both snapshots declare, in qualified-name order.
    pub(crate) fn hits<H: IntoIterator<Item = Hit>>(
        self,
        grade: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        let pairs = self.change.pairs_by_name(|_| true).into_iter();
        pairs.flat_map(grade).collect()
    }

    /// Like `hits`, for the pairs where neither side is private. A private member is not part of
    /// the API a caller reaches, so a change to it is not a break, and a member that gains
    /// visibility from private was never callable before.
    pub(crate) fn api_hits<H: IntoIterator<Item = Hit>>(
        self,
        grade: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        self.hits(|pair| {
            (!pair.old.is_private() && !pair.new.is_private())
                .then(|| grade(pair))
                .into_iter()
                .flatten()
        })
    }

    /// Like `api_hits`, for the pairs whose old symbol is a method or a constructor.
    pub(crate) fn callable_hits<H: IntoIterator<Item = Hit>>(
        self,
        grade: impl Fn(SymbolPair<'a>) -> H,
    ) -> Vec<Hit> {
        self.api_hits(|pair| {
            pair.old
                .is_any(&CALLABLE)
                .then(|| grade(pair))
                .into_iter()
                .flatten()
        })
    }

    /// A hit about the old symbol of the pair, located where the new one is declared.
    pub(crate) fn hit(pair: SymbolPair<'_>) -> Hit {
        Hit::at(pair.old).located_at(pair.new)
    }

    /// Like `hit`, with the `{from}` and `{to}` values of the message, which are also the old and
    /// the new text of the change.
    pub(crate) fn transition(pair: SymbolPair<'_>, from: &str, to: &str) -> Hit {
        Self::hit(pair)
            .with("from", from)
            .with("to", to)
            .change(from, to)
    }

    /// A hit at each public or protected symbol of the old snapshot, in load order, that the new
    /// snapshot no longer declares and that is not still reachable there. A protected member is
    /// part of the API of every subclass, and a documentation run that hides private members shows
    /// a protected member made private as one that is gone.
    pub(crate) fn removed(self) -> Vec<Hit> {
        let (old, new) = (self.change.base(), self.change.head());
        let gone = old
            .symbols()
            .iter()
            .filter(|s| (s.is_public() || s.is_protected()) && !new.declares(s.qualified()));
        gone.filter(|s| !self.goes_with_owner(s))
            .filter(|s| !old.get(s.qualified()).is_some_and(|m| self.is_moved(m)))
            .map(Hit::at)
            .collect()
    }

    /// Whether an enclosing class or module of the symbol is itself gone from the new snapshot, so
    /// the symbol goes with it and the enclosing one is the single removal worth reporting.
    fn goes_with_owner(self, symbol: &Symbol) -> bool {
        let (old, new) = (self.change.base(), self.change.head());
        std::iter::successors(symbol.parent(), |name| old.get(name)?.parent())
            .take(MAX_ANCESTORS)
            .any(|owner| old.declares(owner) && !new.declares(owner))
    }

    /// A hit at each public member of the old snapshot, written with the `from` separator, that
    /// moved to the other scope, located at its twin there.
    pub(crate) fn scope_changes(self, from: &str) -> Vec<Hit> {
        let members = self.change.base().symbols_by_name().into_iter();
        members
            .filter(|o| o.is_public() && o.separator() == Some(from))
            .filter_map(|o| Some(Hit::at(o).located_at(self.scope_twin(o)?)))
            .collect()
    }

    /// Whether the member is still reachable in the new snapshot, through an ancestor of its class
    /// or as the twin in the other scope, so removing it from its class is not a removal.
    pub(crate) fn is_moved(self, member: &Symbol) -> bool {
        let inherited = member.is_any(&MEMBERS)
            && member
                .parent()
                .is_some_and(|parent| self.provided_by(member, parent, &mut Vec::new()));
        inherited || self.scope_twin(member).is_some()
    }

    /// Whether `class` in the new snapshot, or an ancestor of it found through the recorded
    /// superclasses, still lists `text` under `relation` as a supertype.
    pub(crate) fn lists_supertype(self, class: &str, relation: &str, text: &str) -> bool {
        self.lists_within(class, relation, text, 0)
    }

    /// The recursive step of `lists_supertype`, following at most `MAX_ANCESTORS` superclasses.
    fn lists_within(self, class: &str, relation: &str, text: &str, depth: usize) -> bool {
        let Some(symbol) = self.change.head().get(class) else {
            return false;
        };
        let listed = symbol
            .shape()
            .supertypes()
            .iter()
            .any(|(r, t)| r == relation && t == text);
        listed
            || (depth < MAX_ANCESTORS
                && symbol
                    .superclass()
                    .is_some_and(|sup| self.lists_within(&sup, relation, text, depth + 1)))
    }

    /// Whether `class` inherits from `ancestor` in the new version, following the superclasses the
    /// new snapshot records and, for a class it does not declare, the exception classes of Ruby
    /// core. At most `MAX_ANCESTORS` superclasses are followed.
    pub(crate) fn is_subclass_of(self, class: &str, ancestor: &str) -> bool {
        let new = self.change.head();
        let parent = |name: &String| match new.get(name) {
            Some(declared) => declared.superclass(),
            None => CORE_EXCEPTIONS
                .iter()
                .find(|(core, _)| *core == name.trim_start_matches("::"))
                .map(|(_, parent)| (*parent).to_string()),
        };
        std::iter::successors(parent(&class.to_string()), parent)
            .take(MAX_ANCESTORS)
            .any(|name| name.trim_start_matches("::") == ancestor.trim_start_matches("::"))
    }

    /// Whether `class` in the new snapshot, or an ancestor of it, still provides the member: through
    /// a superclass, through a module the class or an ancestor includes (for an instance member),
    /// or through a module it extends (for a singleton member). A module's own included modules
    /// count too.
    fn provided_by(self, member: &Symbol, class: &str, seen: &mut Vec<String>) -> bool {
        let new = self.change.head();
        let Some(sep) = member.separator() else {
            return false;
        };
        if seen.len() >= MAX_ANCESTORS || seen.iter().any(|done| done == class) {
            return false;
        }
        seen.push(class.to_string());
        let Some(owner) = new.get(class) else {
            return false;
        };
        let superclass = owner.superclass();
        let relation = if sep == "#" { "includes" } else { "extends" };
        let modules: Vec<String> = owner
            .shape()
            .supertypes()
            .iter()
            .filter(|(r, text)| r == relation && superclass.as_deref() != Some(text.as_str()))
            .map(|(_, text)| text.clone())
            .collect();
        let via_module = modules
            .iter()
            .any(|module| self.module_provides(member, module, seen));
        via_module
            || superclass.is_some_and(|sup| {
                let candidate = format!("{sup}{sep}{}", member.name());
                new.get(&candidate)
                    .is_some_and(|found| Self::substitutes(member, found))
                    || self.provided_by(member, &sup, seen)
            })
    }

    /// Whether the module, or a module it includes, defines the member as an instance method of its
    /// own. A module's instance methods are what an including class has and what an extending
    /// class gets as singleton methods.
    fn module_provides(self, member: &Symbol, module: &str, seen: &mut Vec<String>) -> bool {
        let new = self.change.head();
        if seen.len() >= MAX_ANCESTORS || seen.iter().any(|done| done == module) {
            return false;
        }
        seen.push(module.to_string());
        let candidate = format!("{module}#{}", member.name());
        if new
            .get(&candidate)
            .is_some_and(|found| Self::substitutes(member, found))
        {
            return true;
        }
        let included: Vec<String> = new.get(module).map_or_else(Vec::new, |symbol| {
            symbol
                .shape()
                .supertypes()
                .iter()
                .filter(|(relation, _)| relation == "includes")
                .map(|(_, text)| text.clone())
                .collect()
        });
        included
            .iter()
            .any(|inner| self.module_provides(member, inner, seen))
    }

    /// Whether `found`, which the new snapshot declares, can stand in for the old `member`: it is
    /// at least as visible, asks for no parameter the old one did not take, and keeps a property's
    /// writer. A provider that narrows the member or asks for more is a change in its own right,
    /// not a move.
    fn substitutes(member: &Symbol, found: &Symbol) -> bool {
        let visible = match (member.rank(), found.rank()) {
            (Some(before), Some(after)) => after >= before,
            _ => !found.is_private(),
        };
        let writer =
            !(member.is_kind(SymbolKind::Property) && !member.is_readonly() && found.is_readonly());
        visible && writer && Self::asks_no_more(member, found)
    }

    /// Whether every parameter `found` requires is one `member` took the same way: a positional
    /// one at the same place, or a keyword one of the same name.
    fn asks_no_more(member: &Symbol, found: &Symbol) -> bool {
        let positional = [ParamKind::PositionalOnly, ParamKind::PositionalOrKeyword];
        let required = |symbol: &Symbol, kinds: &[ParamKind]| {
            symbol
                .passed_as(kinds)
                .into_iter()
                .filter(|p| !p.is_optional())
                .count()
        };
        let keywords = found.passed_as(&[ParamKind::KeywordOnly]);
        let keywords_ok = keywords
            .iter()
            .filter(|p| !p.is_optional())
            .all(|p| member.param_named(p.name()).is_some());
        required(found, &positional) <= member.passed_as(&positional).len() && keywords_ok
    }

    /// The member of the other scope with the same name: `A#m` for `A.m` and `A.m` for `A#m`. Ruby
    /// names a singleton method and an instance method of one name with different separators, so a
    /// method that moved between the two has no symbol under its old name in the new snapshot.
    fn scope_twin(self, member: &Symbol) -> Option<&'a Symbol> {
        let new = self.change.head();
        if !member.is_any(&MEMBERS) || new.declares(member.qualified()) {
            return None;
        }
        let parent = member.parent()?;
        let other = match member.separator()? {
            "#" => ".",
            "." => "#",
            _ => return None,
        };
        new.get(&format!("{parent}{other}{}", member.name()))
    }
}

#[cfg(test)]
#[path = "ruby_change.test.rs"]
mod tests;
