//! What the TypeScript rules ask of one old member and a new member at the same path.

use super::group::Group;
use super::member::Member;
use super::type_text::{Aliases, TypeText};
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::Modifier;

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

    /// The group change as a reader sees it, `class -> interface`, when the group changed.
    fn changed_group(self) -> Option<String>;

    /// The change of the text `read` gives, such as the value or the declared type, as
    /// `old -> new`, when both sides have one and they differ.
    fn changed(self, read: fn(&Symbol) -> Option<&str>) -> Option<String>;

    /// The return type change as `old -> new`, when both sides declare one, they differ, and the
    /// new type is not assignable to the old one.
    fn changed_return(self) -> Option<String>;

    /// The type aliases either side records, to expand names in the two type texts with.
    fn aliases(self) -> Lookup<'a>;

    /// The bases the old member had, in position order, that the new member no longer lists.
    /// A base is named by the target it resolves to, else by its written text.
    fn dropped_bases(self) -> Vec<&'a str>;

    /// Each old parameter with the new parameter at its position, in old order.
    fn same_position_params(self) -> Vec<(&'a Param, &'a Param)>;

    /// The old parameters whose position the new side no longer has.
    fn removed_params(self) -> Vec<&'a Param>;

    /// The new parameters whose position the old side did not have.
    fn added_params(self) -> Vec<&'a Param>;
}

/// The type aliases of one pair: the definitions either side records for a name.
#[derive(Clone, Copy)]
pub(crate) struct Lookup<'a> {
    /// The old member.
    old: &'a Symbol,
    /// The new member.
    new: &'a Symbol,
}

impl Aliases for Lookup<'_> {
    fn definition(&self, name: &str) -> Option<String> {
        self.old
            .alias_text(name)
            .or_else(|| self.new.alias_text(name))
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

    fn changed_group(self) -> Option<String> {
        let (old, new) = (self.old.group(), self.new.group());
        let word = |group: Option<Group>| group.map_or("", Group::as_str);
        (old != new).then(|| format!("{} -> {}", word(old), word(new)))
    }

    fn changed(self, read: fn(&Symbol) -> Option<&str>) -> Option<String> {
        let (old, new) = (read(self.old)?, read(self.new)?);
        (old != new).then(|| format!("{old} -> {new}"))
    }

    fn changed_return(self) -> Option<String> {
        let (old, new) = (self.old.returns()?, self.new.returns()?);
        let narrowed = TypeText::new(new).assignable_with(&TypeText::new(old), &self.aliases());
        (old != new && !narrowed).then(|| format!("{old} -> {new}"))
    }

    fn aliases(self) -> Lookup<'a> {
        Lookup {
            old: self.old,
            new: self.new,
        }
    }

    fn dropped_bases(self) -> Vec<&'a str> {
        let kept = self.new.shape().supertypes_in_order();
        let bases = self.old.shape().supertypes_in_order().iter();
        bases
            .filter(|base| !kept.contains(base))
            .map(String::as_str)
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
