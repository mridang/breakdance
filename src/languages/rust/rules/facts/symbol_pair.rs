//! One symbol as it was in the old snapshot and as it is in the new one.

use std::collections::HashSet;

use super::{Hit, Parameter, Symbol, Transition, WrittenType};

/// The old and the new symbol with the same qualified name, both public.
#[derive(Clone, Copy)]
pub struct SymbolPair<'a> {
    pub old: &'a Symbol,
    pub new: &'a Symbol,
}

impl<'a> SymbolPair<'a> {
    /// The prefix of the modifier words that name an extern ABI.
    const ABI_PREFIX: &'static str = "extern";

    /// A hit at the new symbol, with the given detail.
    pub fn hit(&self, detail: impl Into<String>) -> Hit {
        self.new.hit(detail)
    }

    /// A hit at the new symbol, whose detail is its own name.
    pub fn named_hit(&self) -> Hit {
        self.new.named_hit()
    }

    /// Whether the kind changed between two of `kinds`, such as a struct that became an enum.
    pub fn kind_changed_within(&self, kinds: &[&str]) -> bool {
        self.old.kind() != self.new.kind()
            && kinds.contains(&self.old.kind())
            && kinds.contains(&self.new.kind())
    }

    /// Whether the symbol was not deprecated and is deprecated now.
    pub fn newly_deprecated(&self) -> bool {
        !self.old.is_deprecated() && self.new.is_deprecated()
    }

    /// Whether the symbol gained this modifier word.
    pub fn gained_modifier(&self, word: &str) -> bool {
        self.new.has(word) && !self.old.has(word)
    }

    /// Whether the symbol lost this modifier word.
    pub fn lost_modifier(&self, word: &str) -> bool {
        self.old.has(word) && !self.new.has(word)
    }

    /// The extern ABI words that were removed or added, removed ones first.
    pub fn changed_abi_words(&self) -> Vec<String> {
        let removed = self
            .old
            .modifiers()
            .iter()
            .filter(|word| word.starts_with(Self::ABI_PREFIX) && !self.new.has(word));
        let added = self
            .new
            .modifiers()
            .iter()
            .filter(|word| word.starts_with(Self::ABI_PREFIX) && !self.old.has(word));
        removed.chain(added).cloned().collect()
    }

    /// The types the new symbol relates to through `relation` that the old one did not.
    pub fn added_relations(&self, relation: &str) -> Vec<WrittenType<'a>> {
        let kept: HashSet<&str> = self
            .old
            .related(relation)
            .iter()
            .map(|written| written.name())
            .collect();
        self.new
            .related(relation)
            .into_iter()
            .filter(|written| !kept.contains(written.name()))
            .collect()
    }

    /// The types the old symbol relates to through `relation` that the new one no longer does.
    pub fn removed_relations(&self, relation: &str) -> Vec<WrittenType<'a>> {
        let kept: HashSet<&str> = self
            .new
            .related(relation)
            .iter()
            .map(|written| written.name())
            .collect();
        self.old
            .related(relation)
            .into_iter()
            .filter(|written| !kept.contains(written.name()))
            .collect()
    }

    /// The parameters the new function has past the end of the old parameter list.
    pub fn added_parameters(&self) -> Vec<&'a Parameter> {
        self.new
            .parameters()
            .iter()
            .skip(self.old.parameters().len())
            .collect()
    }

    /// The parameters the old function had past the end of the new parameter list.
    pub fn removed_parameters(&self) -> Vec<&'a Parameter> {
        self.old
            .parameters()
            .iter()
            .skip(self.new.parameters().len())
            .collect()
    }

    /// The type change of each parameter at the same position whose written type changed.
    pub fn retyped_parameters(&self) -> Vec<Transition<'a>> {
        self.old
            .parameters()
            .iter()
            .zip(self.new.parameters())
            .filter_map(|(from, to)| {
                Transition::between(Some(from.name()), from.written_type(), to.written_type())
            })
            .collect()
    }

    /// The written type change of the symbol, when both sides record one and they differ.
    pub fn type_transition(&self) -> Option<Transition<'a>> {
        Transition::between(None, self.old.written_type(), self.new.written_type())
    }

    /// The return type change of the symbol, when both sides record one and they differ.
    pub fn return_transition(&self) -> Option<Transition<'a>> {
        Transition::between(None, self.old.returns(), self.new.returns())
    }

    /// The value change of the symbol, when both sides record one and they differ.
    pub fn value_transition(&self) -> Option<Transition<'a>> {
        Transition::between(None, self.old.value(), self.new.value())
    }

    /// Whether the old symbol was dyn compatible and the new one is not.
    pub fn lost_dyn_compatibility(&self) -> bool {
        self.old.has_attribute("ext.dyn_compatible", "true")
            && self.new.has_attribute("ext.dyn_compatible", "false")
    }
}
