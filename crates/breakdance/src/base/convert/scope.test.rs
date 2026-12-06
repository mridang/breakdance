//! Unit tests for `scope`, kept beside the code they check.

use super::*;
use crate::model::{Kind, Origin, Param, ParamKind, Signature, Supertype, Symbol};

/// A type parameter with no bounds or default.
fn param(name: &str) -> TypeParam {
    TypeParam {
        name: name.into(),
        bounds: vec![],
        variance: None,
        default: None,
    }
}

/// A reference to a type text that a language read as an unknown name.
fn unknown(text: &str) -> TypeRef {
    TypeRef::text(text)
}

#[test]
/// A scope holds the names of the parameters it was opened with.
fn of_holds_the_parameter_names() {
    let scope = Scope::of(&[param("T")]);
    assert!(scope.contains("T"));
    assert!(!scope.contains("U"));
}

#[test]
/// An empty scope holds no names.
fn default_scope_is_empty() {
    assert!(Scope::default().is_empty());
}

#[test]
/// Extending a scope keeps its names and adds the new ones.
fn extended_keeps_own_names_and_adds_more() {
    let scope = Scope::of(&[param("T")]).extended(&[param("U")]);
    assert!(scope.contains("T"));
    assert!(scope.contains("U"));
}

#[test]
/// Joining an outer scope adds its names after the own ones.
fn joined_adds_the_outer_names() {
    let scope = Scope::of(&[param("T")]).joined(&Scope::of(&[param("K")]));
    assert!(scope.contains("T"));
    assert!(scope.contains("K"));
}

#[test]
/// A reference to a type parameter in scope is marked with no target.
fn mark_sets_type_parameter_origin_and_clears_target() {
    let t = TypeRef {
        origin: Origin::Unknown,
        target: Some("x.T".into()),
        ..unknown("T")
    };
    let marked = Scope::of(&[param("T")]).mark(t);
    assert_eq!(marked.origin, Origin::TypeParam);
    assert_eq!(marked.target, None);
}

#[test]
/// A nullable marker does not stop a reference from being matched.
fn mark_ignores_the_nullable_marker() {
    let marked = Scope::of(&[param("T")]).mark(unknown("T?"));
    assert_eq!(marked.origin, Origin::TypeParam);
}

#[test]
/// A reference in scope is marked inside the arguments of another type.
fn mark_recurses_into_arguments() {
    let list = TypeRef {
        args: vec![unknown("T")],
        ..unknown("List<T>")
    };
    let marked = Scope::of(&[param("T")]).mark(list);
    assert_eq!(marked.args[0].origin, Origin::TypeParam);
    assert_eq!(marked.origin, Origin::Unknown);
}

#[test]
/// A name with arguments is not a type parameter, even if it matches one.
fn mark_does_not_mark_a_name_with_arguments() {
    let t = TypeRef {
        args: vec![unknown("int")],
        ..unknown("T")
    };
    let marked = Scope::of(&[param("T")]).mark(t);
    assert_eq!(marked.origin, Origin::Unknown);
}

#[test]
/// A reference outside the scope keeps its origin and target.
fn mark_leaves_other_names_alone() {
    let t = TypeRef {
        origin: Origin::Internal,
        target: Some("x.Y".into()),
        ..unknown("Y")
    };
    let marked = Scope::of(&[param("T")]).mark(t.clone());
    assert_eq!(marked, t);
}

#[test]
/// Every type reference a symbol carries is marked, including its bounds and supertypes.
fn mark_symbol_marks_every_reference() {
    let symbol = Symbol {
        ty: Some(unknown("T")),
        signature: Some(Signature {
            params: vec![Param {
                name: "a".into(),
                kind: ParamKind::Positional,
                ty: Some(unknown("T")),
                optional: false,
                default: None,
            }],
            returns: Some(unknown("T")),
            throws: vec![unknown("T")],
        }),
        supertypes: vec![Supertype {
            relation: "extends".into(),
            ty: unknown("T"),
        }],
        type_params: vec![TypeParam {
            bounds: vec![unknown("T")],
            default: Some(unknown("T")),
            ..param("U")
        }],
        ..Symbol::new("C#m", Kind::Method, "m")
    };
    let marked = Scope::of(&[param("T")]).mark_symbol(symbol);
    assert_eq!(marked.ty.unwrap().origin, Origin::TypeParam);
    let sig = marked.signature.unwrap();
    assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::TypeParam);
    assert_eq!(sig.returns.unwrap().origin, Origin::TypeParam);
    assert_eq!(sig.throws[0].origin, Origin::TypeParam);
    assert_eq!(marked.supertypes[0].ty.origin, Origin::TypeParam);
    assert_eq!(marked.type_params[0].bounds[0].origin, Origin::TypeParam);
    assert_eq!(
        marked.type_params[0].default.as_ref().unwrap().origin,
        Origin::TypeParam
    );
}

#[test]
/// A member sees the type parameters of the class that owns it, and the class itself does not
/// see its members' own parameters.
fn mark_all_scopes_members_under_their_owner() {
    let class = Symbol {
        type_params: vec![param("T")],
        ..Symbol::new("C", Kind::Class, "C")
    };
    let member = Symbol {
        parent: Some("C".into()),
        ty: Some(unknown("T")),
        ..Symbol::new("C#m", Kind::Field, "m")
    };
    let outside = Symbol {
        ty: Some(unknown("T")),
        ..Symbol::new("D", Kind::Field, "d")
    };
    let marked = Scope::mark_all(vec![class, member, outside]);
    assert_eq!(marked[1].ty.as_ref().unwrap().origin, Origin::TypeParam);
    assert_eq!(marked[2].ty.as_ref().unwrap().origin, Origin::Unknown);
}

#[test]
/// A symbol with no parameter in reach is returned as it was.
fn mark_all_leaves_a_symbol_without_scope_unchanged() {
    let symbol = Symbol {
        ty: Some(unknown("T")),
        ..Symbol::new("D", Kind::Field, "d")
    };
    let marked = Scope::mark_all(vec![symbol.clone()]);
    assert_eq!(marked, vec![symbol]);
}

#[test]
/// A scope built from names holds each name, so a reference to one is in reach.
fn of_names_holds_the_given_names() {
    let scope = Scope::of_names(&["T", "U"]);
    assert!(scope.contains("T"));
    assert!(scope.contains("U"));
    assert!(!scope.contains("V"));
}

#[test]
/// A scope built from no names is empty, as the default scope is.
fn of_names_with_no_names_is_empty() {
    assert!(Scope::of_names(&[]).is_empty());
}

#[test]
/// Type parameters added by position can be read back by their index.
fn with_type_params_finds_a_name_by_position() {
    let scope = Scope::default().with_type_params(&["T", "U"]);
    assert_eq!(scope.type_param_at(0), Some("T"));
    assert_eq!(scope.type_param_at(1), Some("U"));
    assert_eq!(scope.type_param_at(2), None);
}

#[test]
/// Method parameters are kept apart from type parameters, so the same index finds a different
/// name in each.
fn with_method_params_are_kept_apart_from_type_params() {
    let scope = Scope::default()
        .with_type_params(&["T"])
        .with_method_params(&["M"]);
    assert_eq!(scope.type_param_at(0), Some("T"));
    assert_eq!(scope.method_param_at(0), Some("M"));
    assert_eq!(scope.method_param_at(1), None);
}

#[test]
/// Positional parameters are in reach by name as well, so name lookup still finds them.
fn positional_parameters_are_still_in_reach_by_name() {
    let scope = Scope::default()
        .with_type_params(&["T"])
        .with_method_params(&["M"]);
    assert!(scope.contains("T"));
    assert!(scope.contains("M"));
}

#[test]
/// A scope opened from parameters has no positional lookup, as before.
fn positional_lookup_is_empty_by_default() {
    let scope = Scope::of(&[param("T")]);
    assert_eq!(scope.type_param_at(0), None);
    assert_eq!(scope.method_param_at(0), None);
}
