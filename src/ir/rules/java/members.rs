//! Breakages of members of a public container: a member that narrows its access, a method that
//! becomes final, and a member (declared or inherited) that is gone from the new side.

use super::facts::{Side, Sym, rank};
use super::types::is_type;
use crate::ir::vocab::{Modifier, SymbolKind};

/// Access is public or protected.
fn public_or_protected(sym: &Sym) -> bool {
    matches!(rank(sym.visibility), Some(2 | 3))
}

/// The members of public containers (declared or inherited, as `jmem` gives them) whose
/// signature the new side no longer has in the same container, for which `keep` holds. `keep`
/// gets the member and whether the container declares it itself. Yields the container's
/// qualified name and the member.
fn gone<'a>(
    old: &'a Side,
    new: &'a Side,
    keep: impl Fn(&Sym, bool) -> bool + 'a,
) -> Vec<(&'a str, &'a Sym)> {
    let mut out = Vec::new();
    for container in old.symbols() {
        if !old.is_public(&container.qualified) {
            continue;
        }
        let c = container.qualified.as_str();
        for member in old.members(c) {
            let Some(sym) = old.get(&member.id) else {
                continue;
            };
            let own = sym.parent.as_deref() == Some(c);
            if keep(sym, own) && !new.has_member(c, &member.sig) {
                out.push((c, sym));
            }
        }
    }
    out
}

/// The symbols to report for a removal: the member itself for a member the container declares,
/// or the container itself for one it inherited (`inherited`), since the container lost it.
fn removal(
    old: &Side,
    new: &Side,
    keep: impl Fn(&Sym, bool) -> bool,
    inherited: bool,
) -> Vec<String> {
    gone(old, new, keep)
        .into_iter()
        .map(|(c, sym)| {
            if inherited {
                c.to_string()
            } else {
                sym.qualified.clone()
            }
        })
        .collect()
}

/// A member of a public container keeps its id and narrows from public or protected to a lower
/// access level.
pub fn member_less_accessible(old: &Side, new: &Side) -> Vec<String> {
    let mut out = Vec::new();
    for container in old.symbols() {
        if !old.is_public(&container.qualified) {
            continue;
        }
        for member in old.own_members(&container.qualified) {
            let narrows_kind = matches!(
                member.kind,
                Some(
                    SymbolKind::Method
                        | SymbolKind::Field
                        | SymbolKind::Constant
                        | SymbolKind::Constructor
                        | SymbolKind::EnumMember
                )
            );
            if !narrows_kind {
                continue;
            }
            let Some(now) = new.get(&member.qualified) else {
                continue;
            };
            if now.kind != member.kind {
                continue;
            }
            if let (Some(ro), Some(rn)) = (rank(member.visibility), rank(now.visibility)) {
                if ro >= 2 && rn < ro {
                    out.push(member.qualified.clone());
                }
            }
        }
    }
    out
}

/// A public or protected method of a public container (declared or inherited) becomes final.
/// A declared method reports itself; an inherited one reports the container.
pub fn method_now_final(old: &Side, new: &Side) -> Vec<String> {
    let mut out = Vec::new();
    for container in old.symbols() {
        let c = container.qualified.as_str();
        if !old.is_public(c) {
            continue;
        }
        for member in old.members(c) {
            let Some(before) = old.get(&member.id) else {
                continue;
            };
            if before.kind != Some(SymbolKind::Method)
                || !public_or_protected(before)
                || before.modifiers.contains(&Modifier::Final)
            {
                continue;
            }
            let became_final = new.declarations(c, &member.sig).iter().any(|id| {
                new.get(id).is_some_and(|now| {
                    now.kind == Some(SymbolKind::Method) && now.modifiers.contains(&Modifier::Final)
                })
            });
            if became_final {
                let declared_here = before.parent.as_deref() == Some(c);
                out.push(if declared_here {
                    before.qualified.clone()
                } else {
                    c.to_string()
                });
            }
        }
    }
    out
}

pub fn method_removed(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| own && m.kind == Some(SymbolKind::Method) && public_or_protected(m),
        false,
    )
}

pub fn method_removed_in_superclass(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| !own && m.kind == Some(SymbolKind::Method) && public_or_protected(m),
        true,
    )
}

pub fn field_removed(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| {
            own && matches!(m.kind, Some(SymbolKind::Field | SymbolKind::Constant))
                && public_or_protected(m)
        },
        false,
    )
}

pub fn field_removed_in_superclass(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| {
            !own && matches!(m.kind, Some(SymbolKind::Field | SymbolKind::Constant))
                && public_or_protected(m)
        },
        true,
    )
}

pub fn constructor_removed(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| own && m.kind == Some(SymbolKind::Constructor) && public_or_protected(m),
        false,
    )
}

/// Any constant of a public enum, whatever its access.
pub fn enum_constant_removed(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| own && m.kind == Some(SymbolKind::EnumMember),
        false,
    )
}

pub fn nested_type_removed(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| own && is_type(m.kind) && public_or_protected(m),
        false,
    )
}

breakage!(
    MemberLessAccessible,
    "MEMBER_LESS_ACCESSIBLE",
    "{kind} {symbol} became less accessible",
    member_less_accessible
);
breakage!(
    MethodNowFinal,
    "METHOD_NOW_FINAL",
    "public or protected method in {symbol} became final",
    method_now_final
);
breakage!(
    MethodRemoved,
    "METHOD_REMOVED",
    "public {kind} {symbol} was removed",
    method_removed
);
breakage!(
    MethodRemovedInSuperclass,
    "METHOD_REMOVED_IN_SUPERCLASS",
    "{kind} {symbol} no longer inherits a public or protected method",
    method_removed_in_superclass
);
breakage!(
    FieldRemoved,
    "FIELD_REMOVED",
    "public {kind} {symbol} was removed",
    field_removed
);
breakage!(
    FieldRemovedInSuperclass,
    "FIELD_REMOVED_IN_SUPERCLASS",
    "{kind} {symbol} no longer inherits a public or protected field",
    field_removed_in_superclass
);
breakage!(
    ConstructorRemoved,
    "CONSTRUCTOR_REMOVED",
    "public {kind} {symbol} was removed",
    constructor_removed
);
breakage!(
    EnumConstantRemoved,
    "ENUM_CONSTANT_REMOVED",
    "{kind} {symbol} was removed",
    enum_constant_removed
);
breakage!(
    NestedTypeRemoved,
    "NESTED_TYPE_REMOVED",
    "public {kind} {symbol} was removed",
    nested_type_removed
);

#[cfg(test)]
mod tests {
    use super::super::testing::{reported, run, snapshot, sym};
    use super::*;

    const C: &str = "p.C";

    fn container(vis: &str) -> serde_json::Value {
        sym(C, "class", vis, None, &[])
    }

    fn method(id: &str, vis: &str, mods: &[&str]) -> serde_json::Value {
        sym(id, "method", vis, Some(C), mods)
    }

    #[test]
    fn a_public_method_removed_from_a_public_class_is_reported() {
        let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
        let new = snapshot(vec![container("public")]);
        assert_eq!(reported(&run(&MethodRemoved, &old, &new)), ["p.C#m()"]);
    }

    #[test]
    fn a_method_still_declared_with_the_same_signature_is_not_removed() {
        let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
        let new = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
        assert!(run(&MethodRemoved, &old, &new).is_empty());
    }

    #[test]
    fn a_method_removed_from_a_non_public_class_is_not_reported() {
        let old = snapshot(vec![
            container("internal"),
            method("p.C#m()", "public", &[]),
        ]);
        let new = snapshot(vec![container("internal")]);
        assert!(run(&MethodRemoved, &old, &new).is_empty());
    }

    #[test]
    fn a_private_method_removed_is_not_reported() {
        let old = snapshot(vec![container("public"), method("p.C#m()", "private", &[])]);
        let new = snapshot(vec![container("public")]);
        assert!(run(&MethodRemoved, &old, &new).is_empty());
    }

    #[test]
    fn an_inherited_method_lost_is_reported_on_the_container() {
        let old = snapshot(vec![
            with_base(container("public")),
            sym("p.B", "class", "public", None, &[]),
            sym("p.B#m()", "method", "public", Some("p.B"), &[]),
        ]);
        let new = snapshot(vec![
            with_base(container("public")),
            sym("p.B", "class", "public", None, &[]),
        ]);
        let superclass = run(&MethodRemovedInSuperclass, &old, &new);
        assert_eq!(reported(&superclass), [C]);
        // The base lost the method itself, so the base reports its own removal as well.
        assert_eq!(reported(&run(&MethodRemoved, &old, &new)), ["p.B#m()"]);
    }

    #[test]
    fn a_method_that_becomes_final_is_reported_on_the_method() {
        let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
        let new = snapshot(vec![
            container("public"),
            method("p.C#m()", "public", &["final"]),
        ]);
        assert_eq!(reported(&run(&MethodNowFinal, &old, &new)), ["p.C#m()"]);
    }

    #[test]
    fn a_method_that_was_already_final_is_not_reported() {
        let old = snapshot(vec![
            container("public"),
            method("p.C#m()", "public", &["final"]),
        ]);
        let new = snapshot(vec![
            container("public"),
            method("p.C#m()", "public", &["final"]),
        ]);
        assert!(run(&MethodNowFinal, &old, &new).is_empty());
    }

    #[test]
    fn a_public_field_removed_is_reported() {
        let old = snapshot(vec![
            container("public"),
            sym("p.C.f", "field", "public", Some(C), &[]),
        ]);
        let new = snapshot(vec![container("public")]);
        assert_eq!(reported(&run(&FieldRemoved, &old, &new)), ["p.C.f"]);
    }

    #[test]
    fn a_constructor_removed_is_reported() {
        let old = snapshot(vec![
            container("public"),
            sym("p.C#<init>(int)", "constructor", "public", Some(C), &[]),
        ]);
        let new = snapshot(vec![container("public")]);
        assert_eq!(
            reported(&run(&ConstructorRemoved, &old, &new)),
            ["p.C#<init>(int)"]
        );
    }

    #[test]
    fn an_enum_constant_removed_is_reported_whatever_its_access() {
        let old = snapshot(vec![
            sym("p.E", "enum", "public", None, &[]),
            sym("p.E.A", "enum_case", "internal", Some("p.E"), &[]),
        ]);
        let new = snapshot(vec![sym("p.E", "enum", "public", None, &[])]);
        assert_eq!(reported(&run(&EnumConstantRemoved, &old, &new)), ["p.E.A"]);
    }

    #[test]
    fn a_nested_public_type_removed_is_reported() {
        let old = snapshot(vec![
            container("public"),
            sym("p.C.N", "class", "public", Some(C), &[]),
        ]);
        let new = snapshot(vec![container("public")]);
        assert_eq!(reported(&run(&NestedTypeRemoved, &old, &new)), ["p.C.N"]);
    }

    #[test]
    fn a_member_that_narrows_its_access_is_reported() {
        let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
        let new = snapshot(vec![container("public"), method("p.C#m()", "private", &[])]);
        assert_eq!(
            reported(&run(&MemberLessAccessible, &old, &new)),
            ["p.C#m()"]
        );
    }

    #[test]
    fn an_inherited_public_field_lost_is_reported_on_the_container() {
        let old = snapshot(vec![
            with_base(container("public")),
            sym("p.B", "class", "public", None, &[]),
            sym("p.B.f", "field", "public", Some("p.B"), &[]),
        ]);
        let new = snapshot(vec![
            with_base(container("public")),
            sym("p.B", "class", "public", None, &[]),
        ]);
        assert_eq!(reported(&run(&FieldRemovedInSuperclass, &old, &new)), [C]);
    }

    /// Gives the container a superclass `p.B`, so its members are inherited.
    fn with_base(mut class: serde_json::Value) -> serde_json::Value {
        class["supertypes"] = serde_json::json!([{
            "relation": "extends",
            "ty": {"text": "p.B", "origin": "internal", "target": "p.B", "args": [], "nullable": null}
        }]);
        class
    }
}
