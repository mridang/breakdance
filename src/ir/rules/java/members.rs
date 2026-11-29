//! Breakages of members of a public container: a member that narrows its access, a method that
//! becomes final, and a member (declared or inherited) that is gone from the new side.

use super::facts::{Side, Sym, rank, sig_of};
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

/// Whether the container that declares `sym` is public, so the member is API.
fn in_public_container(side: &Side, sym: &Sym) -> bool {
    sym.parent.as_deref().is_some_and(|p| side.is_public(p))
}

/// A public or protected member of a public container, of `kind`, gains (`gained`) or loses a
/// modifier. The member keeps its id, so the change shows on the same symbol.
fn modifier_changed(
    old: &Side,
    new: &Side,
    kind: SymbolKind,
    modifier: Modifier,
    gained: bool,
) -> Vec<String> {
    old.symbols()
        .iter()
        .filter(|o| o.kind == Some(kind) && public_or_protected(o) && in_public_container(old, o))
        .filter(|o| {
            new.get(&o.qualified).is_some_and(|n| {
                let had = o.modifiers.contains(&modifier);
                let has = n.modifiers.contains(&modifier);
                n.kind == Some(kind) && had != has && has == gained
            })
        })
        .map(|o| o.qualified.clone())
        .collect()
}

pub fn method_now_static(old: &Side, new: &Side) -> Vec<String> {
    modifier_changed(old, new, SymbolKind::Method, Modifier::Static, true)
}

pub fn method_now_instance(old: &Side, new: &Side) -> Vec<String> {
    modifier_changed(old, new, SymbolKind::Method, Modifier::Static, false)
}

pub fn field_now_static(old: &Side, new: &Side) -> Vec<String> {
    modifier_changed(old, new, SymbolKind::Field, Modifier::Static, true)
}

pub fn field_now_instance(old: &Side, new: &Side) -> Vec<String> {
    modifier_changed(old, new, SymbolKind::Field, Modifier::Static, false)
}

/// A non-final field of a public container becomes final, so it can no longer be assigned outside
/// its initialiser.
pub fn field_now_final(old: &Side, new: &Side) -> Vec<String> {
    modifier_changed(old, new, SymbolKind::Field, Modifier::Final, true)
}

/// A public or protected constant of a public container has another value on the new side.
pub fn constant_value_changed(old: &Side, new: &Side) -> Vec<String> {
    old.symbols()
        .iter()
        .filter(|o| {
            o.kind == Some(SymbolKind::Constant)
                && public_or_protected(o)
                && in_public_container(old, o)
        })
        .filter(|o| {
            new.get(&o.qualified).is_some_and(|n| {
                n.kind == Some(SymbolKind::Constant)
                    && matches!((&o.value, &n.value), (Some(a), Some(b)) if a != b)
            })
        })
        .map(|o| o.qualified.clone())
        .collect()
}

/// A public or protected field or constant of a public container has another declared type.
pub fn field_type_changed(old: &Side, new: &Side) -> Vec<String> {
    old.symbols()
        .iter()
        .filter(|o| {
            matches!(o.kind, Some(SymbolKind::Field | SymbolKind::Constant))
                && public_or_protected(o)
                && in_public_container(old, o)
        })
        .filter(|o| {
            new.get(&o.qualified)
                .is_some_and(|n| n.kind == o.kind && n.type_text != o.type_text)
        })
        .map(|o| o.qualified.clone())
        .collect()
}

/// A public or protected method of a public container has another result type. The parameter
/// types are part of the method's id, so a changed parameter list is a removed method instead.
pub fn return_type_changed(old: &Side, new: &Side) -> Vec<String> {
    old.symbols()
        .iter()
        .filter(|o| {
            o.kind == Some(SymbolKind::Method)
                && public_or_protected(o)
                && in_public_container(old, o)
        })
        .filter(|o| {
            new.get(&o.qualified).is_some_and(|n| {
                n.kind == Some(SymbolKind::Method)
                    && o.returns.is_some()
                    && n.returns.is_some()
                    && n.returns != o.returns
            })
        })
        .map(|o| o.qualified.clone())
        .collect()
}

/// A public container of `kind` declares an abstract method on the new side that the old side did
/// not have, so every implementer or subclass must now define it. Reported against the container.
fn abstract_method_added(old: &Side, new: &Side, kind: SymbolKind) -> Vec<String> {
    new.symbols()
        .iter()
        .filter(|c| {
            c.kind == Some(kind) && new.is_public(&c.qualified) && old.is_public(&c.qualified)
        })
        .filter(|c| old.get(&c.qualified).is_some_and(|o| o.kind == Some(kind)))
        .filter(|c| kind != SymbolKind::Class || c.modifiers.contains(&Modifier::Abstract))
        .filter(|c| {
            new.own_members(&c.qualified).iter().any(|m| {
                m.kind == Some(SymbolKind::Method)
                    && m.modifiers.contains(&Modifier::Abstract)
                    && !old.has_member(&c.qualified, sig_of(&m.qualified))
            })
        })
        .map(|c| c.qualified.clone())
        .collect()
}

pub fn interface_method_added(old: &Side, new: &Side) -> Vec<String> {
    abstract_method_added(old, new, SymbolKind::Interface)
}

pub fn abstract_method_added_to_class(old: &Side, new: &Side) -> Vec<String> {
    abstract_method_added(old, new, SymbolKind::Class)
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
breakage!(
    MethodNowStatic,
    "METHOD_NOW_STATIC",
    "{kind} {symbol} became static",
    method_now_static
);
breakage!(
    MethodNowInstance,
    "METHOD_NOW_INSTANCE",
    "{kind} {symbol} stopped being static",
    method_now_instance
);
breakage!(
    FieldNowStatic,
    "FIELD_NOW_STATIC",
    "{kind} {symbol} became static",
    field_now_static
);
breakage!(
    FieldNowInstance,
    "FIELD_NOW_INSTANCE",
    "{kind} {symbol} stopped being static",
    field_now_instance
);
breakage!(
    FieldNowFinal,
    "FIELD_NOW_FINAL",
    "{kind} {symbol} became final",
    field_now_final
);
breakage!(
    ConstantValueChanged,
    "CONSTANT_VALUE_CHANGED",
    "{kind} {symbol} changed constant value",
    constant_value_changed
);
breakage!(
    FieldTypeChanged,
    "FIELD_TYPE_CHANGED",
    "{kind} {symbol} changed type",
    field_type_changed
);
breakage!(
    ReturnTypeChanged,
    "RETURN_TYPE_CHANGED",
    "{kind} {symbol} changed return type",
    return_type_changed
);
// Binary compatible (japicmp's METHOD_ADDED_TO_INTERFACE): existing callers and classes still load
// and run, so the change is reported for review rather than counted as breaking.
breakage!(
    MethodAddedToInterface,
    "METHOD_ADDED_TO_INTERFACE",
    "{kind} {symbol} gained an abstract method that implementations must define",
    interface_method_added,
    Review
);
breakage!(
    AbstractMethodAddedToClass,
    "ABSTRACT_METHOD_ADDED_TO_CLASS",
    "{kind} {symbol} gained an abstract method that subclasses must implement",
    abstract_method_added_to_class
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

    fn with_type(mut symbol: serde_json::Value, text: &str) -> serde_json::Value {
        symbol["ty"] = ty_json(text);
        symbol
    }

    fn with_returns(mut symbol: serde_json::Value, text: &str) -> serde_json::Value {
        symbol["signature"] = serde_json::json!({
            "params": [],
            "returns": ty_json(text),
            "throws": [],
        });
        symbol
    }

    fn with_value(mut symbol: serde_json::Value, value: &str) -> serde_json::Value {
        symbol["value"] = serde_json::json!(value);
        symbol
    }

    fn ty_json(text: &str) -> serde_json::Value {
        serde_json::json!({"text": text, "origin": "unknown", "target": null, "args": [], "nullable": null})
    }

    #[test]
    fn a_method_that_becomes_static_is_reported() {
        let old = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
        let new = snapshot(vec![
            container("public"),
            method("p.C#m()", "public", &["static"]),
        ]);
        assert_eq!(reported(&run(&MethodNowStatic, &old, &new)), ["p.C#m()"]);
    }

    #[test]
    fn a_static_method_that_stops_being_static_is_reported() {
        let old = snapshot(vec![
            container("public"),
            method("p.C#m()", "public", &["static"]),
        ]);
        let new = snapshot(vec![container("public"), method("p.C#m()", "public", &[])]);
        assert_eq!(reported(&run(&MethodNowInstance, &old, &new)), ["p.C#m()"]);
    }

    #[test]
    fn a_field_that_becomes_static_is_reported() {
        let old = snapshot(vec![
            container("public"),
            sym("p.C.f", "field", "public", Some(C), &[]),
        ]);
        let new = snapshot(vec![
            container("public"),
            sym("p.C.f", "field", "public", Some(C), &["static"]),
        ]);
        assert_eq!(reported(&run(&FieldNowStatic, &old, &new)), ["p.C.f"]);
    }

    #[test]
    fn a_static_field_that_stops_being_static_is_reported() {
        let old = snapshot(vec![
            container("public"),
            sym("p.C.f", "field", "public", Some(C), &["static"]),
        ]);
        let new = snapshot(vec![
            container("public"),
            sym("p.C.f", "field", "public", Some(C), &[]),
        ]);
        assert_eq!(reported(&run(&FieldNowInstance, &old, &new)), ["p.C.f"]);
    }

    #[test]
    fn a_field_that_becomes_final_is_reported() {
        let old = snapshot(vec![
            container("public"),
            sym("p.C.f", "field", "public", Some(C), &[]),
        ]);
        let new = snapshot(vec![
            container("public"),
            sym("p.C.f", "field", "public", Some(C), &["final"]),
        ]);
        assert_eq!(reported(&run(&FieldNowFinal, &old, &new)), ["p.C.f"]);
    }

    #[test]
    fn a_constant_whose_value_changes_is_reported() {
        let constant = |value: &str| {
            with_value(
                sym("p.C.K", "constant", "public", Some(C), &["static", "final"]),
                value,
            )
        };
        let old = snapshot(vec![container("public"), constant("1")]);
        let new = snapshot(vec![container("public"), constant("2")]);
        assert_eq!(reported(&run(&ConstantValueChanged, &old, &new)), ["p.C.K"]);
    }

    #[test]
    fn a_field_whose_type_changes_is_reported() {
        let old = snapshot(vec![
            container("public"),
            with_type(sym("p.C.f", "field", "public", Some(C), &[]), "int"),
        ]);
        let new = snapshot(vec![
            container("public"),
            with_type(sym("p.C.f", "field", "public", Some(C), &[]), "long"),
        ]);
        assert_eq!(reported(&run(&FieldTypeChanged, &old, &new)), ["p.C.f"]);
    }

    #[test]
    fn a_method_whose_return_type_changes_is_reported() {
        let old = snapshot(vec![
            container("public"),
            with_returns(method("p.C#m()", "public", &[]), "int"),
        ]);
        let new = snapshot(vec![
            container("public"),
            with_returns(method("p.C#m()", "public", &[]), "long"),
        ]);
        assert_eq!(reported(&run(&ReturnTypeChanged, &old, &new)), ["p.C#m()"]);
    }

    #[test]
    fn an_abstract_method_added_to_a_public_interface_is_reported_on_the_interface() {
        let interface = |with_method: bool| {
            let mut out = vec![sym("p.I", "interface", "public", None, &[])];
            if with_method {
                out.push(sym(
                    "p.I#m()",
                    "method",
                    "public",
                    Some("p.I"),
                    &["abstract"],
                ));
            }
            out
        };
        let old = snapshot(interface(false));
        let new = snapshot(interface(true));
        assert_eq!(reported(&run(&MethodAddedToInterface, &old, &new)), ["p.I"]);
    }

    #[test]
    fn an_abstract_method_added_to_an_interface_is_review_not_breaking() {
        let old = snapshot(vec![sym("p.I", "interface", "public", None, &[])]);
        let new = snapshot(vec![
            sym("p.I", "interface", "public", None, &[]),
            sym("p.I#m()", "method", "public", Some("p.I"), &["abstract"]),
        ]);
        let found = run(&MethodAddedToInterface, &old, &new);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, crate::ir::rule::Severity::Review);
    }

    #[test]
    fn an_abstract_method_added_to_an_abstract_class_is_reported_on_the_class() {
        let abstract_class = |with_method: bool| {
            let mut out = vec![sym(C, "class", "public", None, &["abstract"])];
            if with_method {
                out.push(method("p.C#m()", "public", &["abstract"]));
            }
            out
        };
        let old = snapshot(abstract_class(false));
        let new = snapshot(abstract_class(true));
        assert_eq!(reported(&run(&AbstractMethodAddedToClass, &old, &new)), [C]);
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
