//! What the TypeScript rules ask of one old member and a new member at the same path.

use super::group::Group;
use super::member::Member;
use super::type_text::{Aliases, TypeText};
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::{Modifier, SymbolKind};
use std::collections::BTreeMap;

/// The TypeScript reading of a member paired by path. Parameters are matched by position, so a
/// renamed parameter is the same parameter.
pub(crate) trait TypeScriptPair<'a> {
    /// Whether both sides are in the group.
    fn both_are(self, group: Group) -> bool;

    /// Whether both sides are in a group that passes the test.
    fn both_satisfy(self, test: fn(Group) -> bool) -> bool;

    /// Whether the new side carries the modifier and the old one did not.
    fn gained(self, modifier: Modifier) -> bool;

    /// Whether the old side carried the modifier and the new one does not.
    fn lost(self, modifier: Modifier) -> bool;

    /// The change of the declared type text `read` gives, as `old -> new`, when both sides have
    /// one and the types differ. Aliases are expanded on both sides, so a name and the type it
    /// stands for are the same type, and a type that only widens is still a change.
    fn changed_type(self, read: fn(&Symbol) -> Option<&str>) -> Option<String>;

    /// The return type change as `old -> new`, when both sides declare one, they differ, and the
    /// new type is not assignable to the old one.
    fn changed_return(self) -> Option<String>;

    /// The old and the new group word, when both sides have a group and the groups differ.
    fn changed_group_texts(self) -> Option<(&'static str, &'static str)>;

    /// The old and the new text `read` gives, when both sides have one and they differ.
    fn changed_texts(self, read: fn(&Symbol) -> Option<&str>) -> Option<(&'a str, &'a str)>;

    /// The old and the new declared type text `read` gives, when both sides have one and the types
    /// differ, aliases expanded as `changed_type` expands them.
    fn changed_type_texts(self, read: fn(&Symbol) -> Option<&str>) -> Option<(&'a str, &'a str)>;

    /// The old and the new return type, when both sides declare one, they differ, and the new type
    /// is not assignable to the old one.
    fn changed_return_texts(self) -> Option<(&'a str, &'a str)>;

    /// The type aliases either side records, to expand names in the two type texts with.
    fn aliases(self) -> Lookup<'a>;

    /// The bases the old member had, in position order, that the new member no longer lists.
    /// A base is named by the target it resolves to, else by its written text. A class that
    /// stops implementing a type keeps every member it had, so an `implements` base of a class is
    /// not dropped.
    fn dropped_bases(self) -> Vec<&'a str>;

    /// Whether the new side carries the raw modifier word and the old one did not.
    fn gained_word(self, word: &str) -> bool;

    /// Whether the old side carried the raw modifier word and the new one does not.
    fn lost_word(self, word: &str) -> bool;

    /// The interfaces an old class implemented that the new class no longer lists, in position
    /// order. Only a class has them; a base it extends is `dropped_bases`.
    fn dropped_implements(self) -> Vec<&'a str>;

    /// Each old parameter with the new parameter at its position, in old order.
    fn same_position_params(self) -> Vec<(&'a Param, &'a Param)>;

    /// The old parameters whose position the new side no longer has.
    fn removed_params(self) -> Vec<&'a Param>;

    /// The new parameters whose position the old side did not have.
    fn added_params(self) -> Vec<&'a Param>;
}

/// The type aliases of one pair: the definitions either side records for a name, and the type
/// parameters of the declaration the pair sits in that the new version renames or adds.
pub(crate) struct Lookup<'a> {
    /// The old member.
    old: &'a Symbol,
    /// The new member.
    new: &'a Symbol,
    /// The old name of each type parameter the new declaration renames, with its new name.
    renames: BTreeMap<String, String>,
    /// The name of each type parameter the new declaration adds with a default, with that default.
    extras: BTreeMap<String, String>,
    /// Whether the new declaration puts a type parameter name at another position.
    swapped: bool,
}

impl<'a> Lookup<'a> {
    /// Whether the type parameters in scope differ between the two sides. A constructor returns
    /// its own class, so its return type then repeats the change the class reports.
    fn scope_changed(&self) -> bool {
        self.old.type_scope() != self.new.type_scope()
    }

    /// The lookup of the pair. Type parameters are matched by position, because a caller writes
    /// the arguments and never the names.
    fn of(old: &'a Symbol, new: &'a Symbol) -> Self {
        let (before, after) = (old.type_scope(), new.type_scope());
        let old_names: Vec<&String> = before.iter().map(|b| &b.0).collect();
        // A name that moves to another position (a swap) is no rename: the type parameters
        // report the change once, so the types that name them are not reported again.
        let swapped = before
            .iter()
            .zip(&after)
            .any(|(b, a)| b.0 != a.0 && old_names.contains(&&a.0));
        let renames = before
            .iter()
            .zip(&after)
            .filter(|(b, a)| b.0 != a.0)
            .map(|(b, a)| (b.0.clone(), a.0.clone()))
            .collect();
        let extras = after
            .iter()
            .skip(before.len())
            .filter_map(|(name, default)| Some((name.clone(), default.clone()?)))
            .collect();
        Self {
            old,
            new,
            renames,
            extras,
            swapped,
        }
    }
}

impl Aliases for Lookup<'_> {
    fn definition(&self, name: &str) -> Option<String> {
        self.old
            .alias_text(name)
            .or_else(|| self.new.alias_text(name))
    }

    fn defaults(&self, name: &str) -> Option<Vec<Option<String>>> {
        self.new
            .alias_defaults(name)
            .or_else(|| self.old.alias_defaults(name))
    }

    fn old_side(&self, text: &str) -> String {
        TypeText::substitute(text, &self.renames)
    }

    fn new_side(&self, text: &str) -> String {
        TypeText::substitute(text, &self.extras)
    }
}

impl<'a> TypeScriptPair<'a> for SymbolPair<'a> {
    fn both_are(self, group: Group) -> bool {
        self.old.group() == Some(group) && self.new.group() == Some(group)
    }

    fn both_satisfy(self, test: fn(Group) -> bool) -> bool {
        self.old.group().is_some_and(test) && self.new.group().is_some_and(test)
    }

    fn gained(self, modifier: Modifier) -> bool {
        self.new.has(modifier) && !self.old.has(modifier)
    }

    fn lost(self, modifier: Modifier) -> bool {
        self.old.has(modifier) && !self.new.has(modifier)
    }

    fn gained_word(self, word: &str) -> bool {
        self.new.has_modifier(word) && !self.old.has_modifier(word)
    }

    fn lost_word(self, word: &str) -> bool {
        self.old.has_modifier(word) && !self.new.has_modifier(word)
    }

    fn changed_group_texts(self) -> Option<(&'static str, &'static str)> {
        let (old, new) = (self.old.group(), self.new.group());
        let word = |group: Option<Group>| group.map_or("", Group::as_str);
        (old != new).then(|| (word(old), word(new)))
    }

    fn changed_texts(self, read: fn(&Symbol) -> Option<&str>) -> Option<(&'a str, &'a str)> {
        let (old, new) = (read(self.old)?, read(self.new)?);
        (old != new).then_some((old, new))
    }

    fn changed_type(self, read: fn(&Symbol) -> Option<&str>) -> Option<String> {
        self.changed_type_texts(read)
            .map(|(old, new)| format!("{old} -> {new}"))
    }

    fn changed_type_texts(self, read: fn(&Symbol) -> Option<&str>) -> Option<(&'a str, &'a str)> {
        let (old, new) = (read(self.old)?, read(self.new)?);
        let aliases = self.aliases();
        if aliases.swapped {
            return None;
        }
        let (seen_old, seen_new) = (
            TypeText::new(aliases.old_side(old)),
            TypeText::new(aliases.new_side(new)),
        );
        let same = seen_old.assignable_with(&seen_new, &aliases)
            && seen_new.assignable_with(&seen_old, &aliases);
        let extended =
            seen_old.gains_optional_params(&seen_new) || seen_old.gains_optional_members(&seen_new);
        (!same && !extended).then_some((old, new))
    }

    fn changed_return(self) -> Option<String> {
        self.changed_return_texts()
            .map(|(old, new)| format!("{old} -> {new}"))
    }

    fn changed_return_texts(self) -> Option<(&'a str, &'a str)> {
        let (old, new) = (self.old.returns()?, self.new.returns()?);
        let aliases = self.aliases();
        if self.old.is_kind(SymbolKind::Constructor) && aliases.scope_changed() {
            return None;
        }
        let (seen_old, seen_new) = (
            TypeText::new(aliases.old_side(old)),
            TypeText::new(aliases.new_side(new)),
        );
        let narrowed = seen_new.assignable_with(&seen_old, &aliases);
        (!narrowed).then_some((old, new))
    }

    fn aliases(self) -> Lookup<'a> {
        Lookup::of(self.old, self.new)
    }

    fn dropped_bases(self) -> Vec<&'a str> {
        let kept = self.new.shape().supertypes_in_order();
        let class = self.old.group() == Some(Group::Class);
        let bases = self.old.shape().supertype_relations().iter();
        bases
            .filter(|(relation, base)| {
                !((class && relation.as_str() == "implements") || kept.contains(base))
            })
            .map(|(_, base)| base.as_str())
            .collect()
    }

    fn dropped_implements(self) -> Vec<&'a str> {
        let kept = self.new.shape().supertypes_in_order();
        let class =
            self.old.group() == Some(Group::Class) && self.new.group() == Some(Group::Class);
        let bases = self.old.shape().supertype_relations().iter();
        bases
            .filter(|(relation, base)| {
                class && relation.as_str() == "implements" && !kept.contains(base)
            })
            .map(|(_, base)| base.as_str())
            .collect()
    }

    fn same_position_params(self) -> Vec<(&'a Param, &'a Param)> {
        let old = self.old.params().iter();
        old.filter_map(|p| Some((p, self.new.parameter_at(p.position())?)))
            .collect()
    }

    fn removed_params(self) -> Vec<&'a Param> {
        let old = self.old.params().iter();
        old.filter(|p| self.new.parameter_at(p.position()).is_none())
            .collect()
    }

    fn added_params(self) -> Vec<&'a Param> {
        let new = self.new.params().iter();
        new.filter(|p| self.old.parameter_at(p.position()).is_none())
            .collect()
    }
}

#[cfg(test)]
#[path = "pair.test.rs"]
mod tests;
