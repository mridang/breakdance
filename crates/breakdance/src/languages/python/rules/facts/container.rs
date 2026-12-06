//! The old-side containers whose implementers a new member breaks: a Protocol, or an ABC.

use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::SymbolKind;

/// A container kind whose implementers a new member can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Container {
    /// Every member of a Protocol is required of its structural implementers.
    Protocol,
    /// Only an abstract member of an ABC is required of its subclasses.
    AbstractBase,
}

impl Container {
    /// The container kind of an old-side symbol, or `None` when adding members breaks nothing.
    pub(crate) fn of(owner: &Symbol) -> Option<Container> {
        let bases = owner.shape().related("extends");
        if owner.is_kind(SymbolKind::Protocol) {
            Some(Container::Protocol)
        } else if owner.is_kind(SymbolKind::Class)
            && bases.iter().any(|text| matches!(*text, "ABC" | "abc.ABC"))
        {
            Some(Container::AbstractBase)
        } else {
            None
        }
    }

    /// Whether adding the member to this container breaks its implementers. Every member of a
    /// Protocol does; only an abstract member of an ABC does.
    pub(crate) fn requires(self, member: &Symbol) -> bool {
        self == Container::Protocol || member.has_modifier("abstract")
    }

    /// The detail a finding names for a container with this qualified name.
    pub(crate) fn detail(self, name: &str) -> String {
        match self {
            Container::Protocol => format!("protocol {name}"),
            Container::AbstractBase => format!("abstract base class {name}"),
        }
    }
}
