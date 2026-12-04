//! Whether a method binds its receiver: the scope a method is compared by.

use super::py_change::MemberPair;
use crate::ir::rules::core::symbol::Symbol;

/// What a method binds its first argument to. A method is instance-bound unless it is a
/// `staticmethod` (modifier `static`) or a `classmethod` (the adapter keeps that word as a raw
/// modifier).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    /// The method takes the instance as its receiver.
    Instance,
    /// The method takes the class as its receiver.
    Class,
    /// The method takes no receiver.
    Static,
}

impl Scope {
    /// The scope of a method, read from its modifiers. The adapter writes them sorted, so a
    /// method that carries both words is a `classmethod`, the first of the two.
    pub(crate) fn of(symbol: &Symbol) -> Scope {
        if symbol.has_modifier("classmethod") {
            Scope::Class
        } else if symbol.has_modifier("static") {
            Scope::Static
        } else {
            Scope::Instance
        }
    }

    /// The scope change of a method pair as `old -> new`, when the scope changed and `wanted`
    /// accepts the new scope.
    pub(crate) fn change(pair: &MemberPair<'_>, wanted: fn(Scope) -> bool) -> Option<String> {
        let (old, new) = (Scope::of(pair.old), Scope::of(pair.new));
        (old != new && wanted(new)).then(|| format!("{} -> {}", old.word(), new.word()))
    }

    /// The word a finding prints for the scope.
    fn word(self) -> &'static str {
        match self {
            Scope::Instance => "instance",
            Scope::Class => "classmethod",
            Scope::Static => "static",
        }
    }
}
