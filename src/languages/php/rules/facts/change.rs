//! One symbol that exists in both snapshots, with the old and new facts of it. Each method grades
//! one kind of breaking change and returns the details of the changes it finds.

use crate::ir::vocab::{Modifier, SymbolKind};
use crate::languages::php::rules::facts::comparison::Comparison;
use crate::languages::php::rules::facts::signature::Signature;
use crate::languages::php::rules::facts::symbol::Symbol;

/// One symbol present in both snapshots under the same qualified name, with the comparison it is
/// in.
#[derive(Clone, Copy)]
pub(crate) struct Change<'a> {
    pub(crate) comparison: &'a Comparison,
    /// Qualified name of the symbol, the same in both snapshots.
    pub(crate) qualified: &'a str,
    pub(crate) old: &'a Symbol,
    pub(crate) new: &'a Symbol,
}

impl Change<'_> {
    /// True when the symbol has the given kind in both snapshots.
    fn stays_kind(&self, kind: SymbolKind) -> bool {
        self.old.is_kind(kind) && self.new.is_kind(kind)
    }

    /// The modifier is gained: the new symbol has it and the old one did not, on a symbol of kind.
    pub(crate) fn gained_modifier(&self, kind: SymbolKind, modifier: Modifier) -> Vec<String> {
        if self.stays_kind(kind)
            && !self.old.has_modifier(modifier)
            && self.new.has_modifier(modifier)
        {
            vec![modifier.as_str().to_string()]
        } else {
            vec![]
        }
    }

    /// The symbol changed from one kind to another. The detail is the new kind word.
    pub(crate) fn changed_kind(&self, from: SymbolKind, to: SymbolKind) -> Vec<String> {
        if self.old.is_kind(from) && self.new.is_kind(to) {
            vec![to.as_str().to_ascii_lowercase()]
        } else {
            vec![]
        }
    }

    /// The symbol is now `@internal` and was not before, when the group applies to it.
    fn became_internal(&self, applies: bool) -> Vec<String> {
        if applies && !self.old.internal && self.new.internal {
            vec!["@internal".to_string()]
        } else {
            vec![]
        }
    }

    /// A class, interface or trait became `@internal`.
    pub(crate) fn class_became_internal(&self) -> Vec<String> {
        self.became_internal(self.old.is_class_like())
    }

    /// A property became `@internal`.
    pub(crate) fn property_became_internal(&self) -> Vec<String> {
        self.became_internal(self.stays_kind(SymbolKind::Property))
    }

    /// A function became `@internal`.
    pub(crate) fn function_became_internal(&self) -> Vec<String> {
        self.became_internal(self.stays_kind(SymbolKind::Function))
    }

    /// The visibility of a symbol of kind is narrowed. Public to anything else is always breaking;
    /// protected to private is breaking unless the owning class is final.
    pub(crate) fn visibility_narrowed(&self, kind: SymbolKind) -> Vec<String> {
        if !self.stays_kind(kind) {
            return vec![];
        }
        let (Some(old_rank), Some(new_rank)) =
            (self.old.visibility_rank(), self.new.visibility_rank())
        else {
            return vec![];
        };
        if new_rank >= old_rank {
            return vec![];
        }
        if old_rank == 2 {
            vec![format!("public -> {}", self.new.visibility_word())]
        } else if new_rank == 0 && !self.owner_is_final() {
            vec!["protected -> private".to_string()]
        } else {
            vec![]
        }
    }

    /// The class that contains the old symbol is final. A protected member of a final class is not
    /// reachable from outside, so its reduction to private is not breaking.
    fn owner_is_final(&self) -> bool {
        self.comparison
            .old
            .parent_of(self.old)
            .is_some_and(|owner| owner.has_modifier(Modifier::Final))
    }

    /// The symbol of kind became static or became an instance member.
    pub(crate) fn scope_changed(&self, kind: SymbolKind) -> Vec<String> {
        if !self.stays_kind(kind) {
            return vec![];
        }
        match (
            self.old.has_modifier(Modifier::Static),
            self.new.has_modifier(Modifier::Static),
        ) {
            (true, false) => vec!["static -> instance".to_string()],
            (false, true) => vec!["instance -> static".to_string()],
            _ => vec![],
        }
    }

    /// The value text of a non-private constant differs, shown as `old -> new`.
    pub(crate) fn constant_value_changed(&self) -> Vec<String> {
        if !self.stays_kind(SymbolKind::Constant) || !self.old.is_reachable_outside() {
            return vec![];
        }
        match (self.old.attribute(), self.new.attribute()) {
            (Some(old), Some(new)) if old.value != new.value => {
                vec![format!("{} -> {}", old.value, new.value)]
            }
            _ => vec![],
        }
    }

    /// The default value of a property differs. A missing default reads as `null`.
    pub(crate) fn property_default_changed(&self) -> Vec<String> {
        if !self.stays_kind(SymbolKind::Property) {
            return vec![];
        }
        match (self.old.attribute(), self.new.attribute()) {
            (Some(old), Some(new)) if old.value_or_null() != new.value_or_null() => {
                vec![format!(
                    "{} -> {}",
                    old.value_or_null(),
                    new.value_or_null()
                )]
            }
            _ => vec![],
        }
    }

    /// The native type of a property differs, shown with each type as a short label.
    pub(crate) fn property_type_changed(&self) -> Vec<String> {
        if !self.stays_kind(SymbolKind::Property) {
            return vec![];
        }
        match (self.old.attribute(), self.new.attribute()) {
            (Some(old), Some(new)) if old.ty != new.ty => {
                vec![format!("{} -> {}", old.type_label(), new.type_label())]
            }
            _ => vec![],
        }
    }

    /// Every ancestor the old snapshot gives a class-like symbol that the new one no longer gives
    /// it.
    pub(crate) fn supertypes_removed(&self) -> Vec<String> {
        if !self.old.is_class_like() {
            return vec![];
        }
        let new_ancestors = self.comparison.new.ancestors(self.qualified);
        self.comparison
            .old
            .ancestors(self.qualified)
            .difference(&new_ancestors)
            .cloned()
            .collect()
    }

    /// The signatures of both sides, when the old symbol is a callable reachable from outside.
    fn callable_signatures(&self) -> Option<(&Signature, &Signature)> {
        if !self.old.is_callable() || !self.old.is_reachable_outside() {
            return None;
        }
        match (&self.old.signature, &self.new.signature) {
            (Some(old), Some(new)) => Some((old, new)),
            _ => None,
        }
    }

    /// Each parameter the old callable had that the new one no longer has.
    pub(crate) fn parameter_removed(&self) -> Vec<String> {
        self.callable_signatures()
            .map(|(old, new)| {
                old.params
                    .iter()
                    .skip(new.params.len())
                    .map(|p| p.name.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Each parameter the new callable adds past the old parameter list that is required.
    pub(crate) fn parameter_required_added(&self) -> Vec<String> {
        self.callable_signatures()
            .map(|(old, new)| {
                new.params
                    .iter()
                    .enumerate()
                    .filter(|(i, p)| *i >= old.params.len() && p.is_required())
                    .map(|(_, p)| p.name.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Each old optional parameter that the new callable requires.
    pub(crate) fn parameter_required_changed(&self) -> Vec<String> {
        self.callable_signatures()
            .map(|(old, new)| {
                old.params
                    .iter()
                    .zip(&new.params)
                    .filter(|(op, np)| op.is_optional_positional() && np.is_required())
                    .map(|(_, np)| np.name.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Each parameter that changed between variadic and positional, matched by name.
    pub(crate) fn parameter_kind_changed(&self) -> Vec<String> {
        self.callable_signatures()
            .map(|(old, new)| {
                old.params
                    .iter()
                    .filter_map(|op| {
                        let np = new.params.iter().find(|np| np.name == op.name)?;
                        (op.variadic != np.variadic).then(|| {
                            format!("{}: {} -> {}", op.name, op.kind_word(), np.kind_word())
                        })
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Each parameter that changed between by-reference and by-value, matched by position.
    pub(crate) fn parameter_reference_changed(&self) -> Vec<String> {
        self.callable_signatures()
            .map(|(old, new)| {
                old.params
                    .iter()
                    .zip(&new.params)
                    .filter_map(|(op, np)| match (op.by_ref, np.by_ref) {
                        (true, false) => Some(format!("{}: by-reference -> by-value", op.name)),
                        (false, true) => Some(format!("{}: by-value -> by-reference", op.name)),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Each parameter whose type changed to something other than the old type or the old type
    /// with `null` added. A parameter with no type, or `mixed`, accepts every old value.
    pub(crate) fn parameter_type_changed(&self) -> Vec<String> {
        self.callable_signatures()
            .map(|(old, new)| {
                old.params
                    .iter()
                    .zip(&new.params)
                    .filter(|(_, np)| !np.ty.is_empty() && np.ty != "mixed")
                    .filter(|(op, np)| op.ty != np.ty && np.ty != format!("{}|null", op.ty))
                    .map(|(op, np)| format!("{}: {} -> {}", op.name, op.type_label(), np.ty))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// A callable that changed from returning by reference to by value, or the reverse.
    pub(crate) fn return_reference_changed(&self) -> Vec<String> {
        match self.callable_signatures() {
            Some((old, new)) => match (old.returns_by_ref, new.returns_by_ref) {
                (true, false) => vec!["by-reference -> by-value".to_string()],
                (false, true) => vec!["by-value -> by-reference".to_string()],
                _ => vec![],
            },
            None => vec![],
        }
    }

    /// A callable whose declared return type changed, or was dropped. A return type that gains
    /// `null` is not breaking.
    pub(crate) fn return_type_changed(&self) -> Vec<String> {
        if !self.old.is_callable() || !self.old.is_reachable_outside() {
            return vec![];
        }
        let Some(old) = self.old.returns_text() else {
            return vec![];
        };
        match self.new.returns_text() {
            None => vec![format!("{old} -> no type")],
            Some(new) if old != new && old != format!("{new}|null") => {
                vec![format!("{old} -> {new}")]
            }
            Some(_) => vec![],
        }
    }
}
