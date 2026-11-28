//! Breakages of a public type: its kind, its modifiers, its access and its supertypes. A type is
//! a class, interface, enum or annotation. The IR keeps an annotation type as `Attribute`.

use super::facts::{Side, Sym, rank};
use crate::ir::vocab::{Modifier, SymbolKind};

/// Whether the IR kind is one of the four type declarations.
pub fn is_type(kind: Option<SymbolKind>) -> bool {
    matches!(
        kind,
        Some(SymbolKind::Class | SymbolKind::Interface | SymbolKind::Enum | SymbolKind::Attribute)
    )
}

/// Symbols that are public, with every container public, on both sides: the old symbol and its
/// new counterpart by qualified name.
fn public_pairs<'a>(old: &'a Side, new: &'a Side) -> impl Iterator<Item = (&'a Sym, &'a Sym)> {
    old.symbols()
        .iter()
        .filter(move |o| old.is_public(&o.qualified) && new.is_public(&o.qualified))
        .filter_map(move |o| new.get(&o.qualified).map(|n| (o, n)))
}

/// A public type changes between class, interface, enum and annotation.
pub fn class_type_changed(old: &Side, new: &Side) -> Vec<String> {
    public_pairs(old, new)
        .filter(|(o, n)| is_type(o.kind) && is_type(n.kind) && o.kind != n.kind)
        .map(|(o, _)| o.qualified.clone())
        .collect()
}

/// A public class gains the abstract modifier.
pub fn class_now_abstract(old: &Side, new: &Side) -> Vec<String> {
    gains(old, new, SymbolKind::Class, Modifier::Abstract)
}

/// A public class gains the final modifier.
pub fn class_now_final(old: &Side, new: &Side) -> Vec<String> {
    gains(old, new, SymbolKind::Class, Modifier::Final)
}

fn gains(old: &Side, new: &Side, kind: SymbolKind, modifier: Modifier) -> Vec<String> {
    public_pairs(old, new)
        .filter(|(o, n)| {
            o.kind == Some(kind)
                && n.kind == Some(kind)
                && !o.modifiers.contains(&modifier)
                && n.modifiers.contains(&modifier)
        })
        .map(|(o, _)| o.qualified.clone())
        .collect()
}

/// A public type, with public ancestors, narrows to protected, package or private.
pub fn class_less_accessible(old: &Side, new: &Side) -> Vec<String> {
    old.symbols()
        .iter()
        .filter(|o| old.is_public(&o.qualified) && is_type(o.kind))
        .filter(|o| {
            let Some(n) = new.get(&o.qualified) else {
                return false;
            };
            match (rank(o.visibility), rank(n.visibility)) {
                (Some(ro), Some(rn)) => ro >= 2 && rn < ro,
                _ => false,
            }
        })
        .map(|o| o.qualified.clone())
        .collect()
}

/// A direct supertype the public type had is not reached any more, directly or through a new
/// supertype. The supertype is compared by the name the IR gives it on each side.
pub fn supertype_removed(old: &Side, new: &Side) -> Vec<String> {
    public_pairs(old, new)
        .filter(|(o, _)| !o.supers.is_empty())
        .filter(|(o, _)| {
            let reached = new.reaches(&o.qualified);
            o.supers.iter().any(|t| !reached.contains(t))
        })
        .map(|(o, _)| o.qualified.clone())
        .collect()
}

breakage!(
    ClassTypeChanged,
    "CLASS_TYPE_CHANGED",
    "public {kind} {symbol} changed to another kind of type",
    class_type_changed
);
breakage!(
    ClassNowAbstract,
    "CLASS_NOW_ABSTRACT",
    "public {kind} {symbol} became abstract",
    class_now_abstract
);
breakage!(
    ClassNowFinal,
    "CLASS_NOW_FINAL",
    "public {kind} {symbol} became final",
    class_now_final
);
breakage!(
    ClassLessAccessible,
    "CLASS_LESS_ACCESSIBLE",
    "{kind} {symbol} became less accessible",
    class_less_accessible
);
breakage!(
    SupertypeRemoved,
    "SUPERTYPE_REMOVED",
    "{kind} {symbol} no longer has a supertype it had",
    supertype_removed
);

#[cfg(test)]
mod tests {
    use super::super::testing::{reported, run, snapshot, sym, with_supers};
    use super::*;
    use crate::ir::rules::object_removed::ObjectRemoved;

    fn class(id: &str, vis: &str, mods: &[&str]) -> serde_json::Value {
        sym(id, "class", vis, None, mods)
    }

    #[test]
    fn a_type_that_changes_kind_is_reported_once() {
        let old = snapshot(vec![class("p.A", "public", &[])]);
        let new = snapshot(vec![sym("p.A", "interface", "public", None, &[])]);
        assert_eq!(reported(&run(&ClassTypeChanged, &old, &new)), ["p.A"]);
    }

    #[test]
    fn a_type_that_keeps_its_kind_is_not_reported_as_changed() {
        let old = snapshot(vec![class("p.A", "public", &[])]);
        let new = snapshot(vec![class("p.A", "public", &["final"])]);
        assert!(run(&ClassTypeChanged, &old, &new).is_empty());
    }

    #[test]
    fn a_class_that_gains_abstract_is_reported() {
        let old = snapshot(vec![class("p.A", "public", &[])]);
        let new = snapshot(vec![class("p.A", "public", &["abstract"])]);
        assert_eq!(reported(&run(&ClassNowAbstract, &old, &new)), ["p.A"]);
    }

    #[test]
    fn an_abstract_class_that_stays_abstract_is_not_reported() {
        let old = snapshot(vec![class("p.A", "public", &["abstract"])]);
        let new = snapshot(vec![class("p.A", "public", &["abstract"])]);
        assert!(run(&ClassNowAbstract, &old, &new).is_empty());
    }

    #[test]
    fn a_class_that_gains_final_is_reported() {
        let old = snapshot(vec![class("p.A", "public", &[])]);
        let new = snapshot(vec![class("p.A", "public", &["final"])]);
        assert_eq!(reported(&run(&ClassNowFinal, &old, &new)), ["p.A"]);
    }

    #[test]
    fn a_public_class_that_becomes_package_private_is_reported() {
        let old = snapshot(vec![class("p.A", "public", &[])]);
        let new = snapshot(vec![class("p.A", "internal", &[])]);
        assert_eq!(reported(&run(&ClassLessAccessible, &old, &new)), ["p.A"]);
    }

    #[test]
    fn a_class_nested_in_a_non_public_container_is_not_checked() {
        let old = snapshot(vec![
            class("p.Outer", "internal", &[]),
            sym("p.Outer.A", "class", "public", Some("p.Outer"), &[]),
        ]);
        let new = snapshot(vec![
            class("p.Outer", "internal", &[]),
            sym("p.Outer.A", "class", "private", Some("p.Outer"), &[]),
        ]);
        assert!(run(&ClassLessAccessible, &old, &new).is_empty());
    }

    #[test]
    fn a_removed_supertype_is_reported() {
        let old = snapshot(vec![with_supers(
            class("p.A", "public", &[]),
            "extends",
            &["p.Base"],
        )]);
        let new = snapshot(vec![class("p.A", "public", &[])]);
        assert_eq!(reported(&run(&SupertypeRemoved, &old, &new)), ["p.A"]);
    }

    #[test]
    fn a_supertype_still_reached_through_a_new_supertype_is_not_reported() {
        let old = snapshot(vec![
            with_supers(class("p.A", "public", &[]), "extends", &["p.Base"]),
            class("p.Base", "public", &[]),
        ]);
        let new = snapshot(vec![
            with_supers(class("p.A", "public", &[]), "extends", &["p.Mid"]),
            with_supers(class("p.Mid", "public", &[]), "extends", &["p.Base"]),
            class("p.Base", "public", &[]),
        ]);
        assert!(run(&SupertypeRemoved, &old, &new).is_empty());
    }

    #[test]
    fn a_type_removed_from_the_new_side_is_left_to_object_removed() {
        let old = snapshot(vec![class("p.A", "public", &[])]);
        let new = snapshot(vec![]);
        assert!(run(&ClassTypeChanged, &old, &new).is_empty());
        assert!(run(&SupertypeRemoved, &old, &new).is_empty());
        assert_eq!(reported(&run(&ObjectRemoved, &old, &new)), ["p.A"]);
    }
}
