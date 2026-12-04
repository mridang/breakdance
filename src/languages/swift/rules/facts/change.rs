//! One symbol paired across the two snapshots, and one parameter paired within it. Each class
//! answers the questions the rules ask of the old and the new side together.

use super::public::{Public, PublicParam};
use std::collections::BTreeSet;

/// One public symbol present on both sides of a comparison.
#[derive(Debug, Clone, Copy)]
pub struct Change<'a> {
    old: &'a Public,
    new: &'a Public,
}

impl<'a> Change<'a> {
    /// Pairs the old and the new facts of one symbol.
    pub fn between(old: &'a Public, new: &'a Public) -> Self {
        Change { old, new }
    }

    /// The symbol as the old snapshot had it.
    pub fn old(&self) -> &'a Public {
        self.old
    }

    /// The symbol as the new snapshot has it.
    pub fn new(&self) -> &'a Public {
        self.new
    }

    /// Whether the new side gained a modifier word the old side did not have.
    pub fn gained_modifier(&self, word: &str) -> bool {
        !self.old.has_modifier(word) && self.new.has_modifier(word)
    }

    /// Whether the kind word changed. A variable that became a constant keeps its meaning for
    /// callers, so that change is not a kind change.
    pub fn kind_changed(&self) -> bool {
        let (from, to) = (self.old.kind.as_str(), self.new.kind.as_str());
        from != to && !(from == "Variable" && to == "Constant")
    }

    /// The return type as (old, new) when it changed or was removed. A removed return type is
    /// shown as `(none)`.
    pub fn returns_change(&self) -> Option<(&'a str, &'a str)> {
        let (old, new) = (self.old, self.new);
        let from = old.returns.as_deref()?;
        match new.returns.as_deref() {
            Some(to) if to != from => Some((from, to)),
            None => Some((from, "(none)")),
            _ => None,
        }
    }

    /// Each type bound the new side added to a type parameter that also existed before, as
    /// (parameter name, bound).
    pub fn added_type_bounds(&self) -> Vec<(&'a String, &'a String)> {
        let (old, new) = (self.old, self.new);
        new.type_params
            .iter()
            .filter_map(|(name, bounds)| {
                old.type_params.get(name).map(|old_bounds| {
                    bounds
                        .difference(old_bounds)
                        .map(move |b| (name, b))
                        .collect::<Vec<_>>()
                })
            })
            .flatten()
            .collect()
    }

    /// The supertypes the old side had that the new side no longer has, sorted and without
    /// duplicates.
    pub fn lost_supertypes(&self) -> BTreeSet<&'a String> {
        let (old, new) = (self.old, self.new);
        let kept: BTreeSet<&String> = new.supertypes.iter().collect();
        old.supertypes
            .iter()
            .filter(|t| !kept.contains(t))
            .collect()
    }

    /// The parameters present on both sides under the same position and name.
    pub fn matched_params(&self) -> Vec<ParamChange<'a>> {
        let (old, new) = (self.old, self.new);
        old.params
            .iter()
            .filter_map(|a| {
                new.params
                    .iter()
                    .find(|b| b.position == a.position && b.name == a.name)
                    .map(|b| ParamChange { old: a, new: b })
            })
            .collect()
    }

    /// The old parameters whose position the new side no longer has.
    pub fn removed_params(&self) -> Vec<&'a PublicParam> {
        let (old, new) = (self.old, self.new);
        old.params
            .iter()
            .filter(|p| !new.has_param_at(p.position))
            .collect()
    }

    /// The new parameters whose position the old side did not have.
    pub fn added_params(&self) -> Vec<&'a PublicParam> {
        let (old, new) = (self.old, self.new);
        new.params
            .iter()
            .filter(|p| !old.has_param_at(p.position))
            .collect()
    }
}

/// One parameter present on both sides of a callable, as its old and new facts.
#[derive(Debug, Clone, Copy)]
pub struct ParamChange<'a> {
    old: &'a PublicParam,
    new: &'a PublicParam,
}

impl<'a> ParamChange<'a> {
    /// The parameter as the old snapshot had it.
    pub fn old(&self) -> &'a PublicParam {
        self.old
    }

    /// The parameter as the new snapshot has it.
    pub fn new(&self) -> &'a PublicParam {
        self.new
    }

    /// Whether the written type changed.
    pub fn type_changed(&self) -> bool {
        self.old.ty != self.new.ty
    }

    /// The default as (old, new) when both sides have one and they differ.
    pub fn default_change(&self) -> Option<(&'a str, &'a str)> {
        let (old, new) = (self.old, self.new);
        match (&old.default, &new.default) {
            (Some(from), Some(to)) if from != to => Some((from.as_str(), to.as_str())),
            _ => None,
        }
    }

    /// Whether the parameter changed how it is passed, between a value and a by-value kind. A
    /// by-reference parameter is compared by reference instead.
    pub fn kind_changed(&self) -> bool {
        let (old, new) = (self.old, self.new);
        !old.is_by_reference() && !new.is_by_reference() && old.source_kind != new.source_kind
    }

    /// Whether the parameter started or stopped being passed by reference.
    pub fn reference_changed(&self) -> bool {
        self.old.is_by_reference() != self.new.is_by_reference()
    }

    /// Whether the parameter had a default and no longer has one, so callers must pass it.
    pub fn became_required(&self) -> bool {
        self.old.optional && !self.new.optional
    }
}
