//! An old member and the new member at the same path, both with a Griffe kind.

use super::griffe::Griffe;
use crate::ir::schema::SymbolRow;

/// An old member and the new member at the same path. Both have a Griffe kind, so the diff can
/// compare them.
pub struct MemberPair<'a> {
    /// The old-side symbol.
    pub old: &'a SymbolRow,
    /// The new-side symbol.
    pub new: &'a SymbolRow,
    old_kind: Griffe,
    new_kind: Griffe,
}

impl<'a> MemberPair<'a> {
    /// Pairs two symbols, or `None` when either has no Griffe kind.
    pub fn of(old: &'a SymbolRow, new: &'a SymbolRow) -> Option<Self> {
        Some(MemberPair {
            old,
            new,
            old_kind: Griffe::of(old.kind)?,
            new_kind: Griffe::of(new.kind)?,
        })
    }

    /// Whether the member changed its Griffe kind, such as a function that became an attribute.
    pub fn kind_changed(&self) -> bool {
        self.old_kind != self.new_kind
    }

    /// The change of kind as `old -> new`, in Griffe's words.
    pub fn kind_transition(&self) -> String {
        format!("{} -> {}", self.old_kind.as_str(), self.new_kind.as_str())
    }

    /// Whether both sides are functions.
    pub fn is_function(&self) -> bool {
        self.old_kind == Griffe::Function && self.new_kind == Griffe::Function
    }

    /// Whether both sides are classes.
    pub fn is_class(&self) -> bool {
        self.old_kind == Griffe::Class && self.new_kind == Griffe::Class
    }
}
