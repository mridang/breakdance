//! Members a class loses from its superclass, reported on the class.

use super::builders::*;
use super::support::*;
use breakdance::ir::taxonomy::Code;
use breakdance::languages::java::rules::field_declaration_removed::FieldDeclarationRemoved;
use breakdance::languages::java::rules::field_static_overrides_static::FieldStaticOverridesStatic;
use breakdance::languages::java::rules::method_declaration_removed::MethodDeclarationRemoved;
use breakdance::languages::java::rules::superclass_field_removed::SuperclassFieldRemoved;
use breakdance::languages::java::rules::superclass_method_removed::SuperclassMethodRemoved;

#[test]
fn a_method_lost_by_a_public_parent_is_reported_once_on_the_parent() {
    let old = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "public", None, &[]),
        sym("p.B#m()", "method", "public", Some("p.B"), &[]),
    ]);
    let new = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "public", None, &[]),
    ]);
    assert!(run(&SuperclassMethodRemoved, &old, &new).is_empty());
    assert_eq!(
        reported(&run(&MethodDeclarationRemoved, &old, &new)),
        ["p.B#m()"]
    );
}

#[test]
fn a_field_lost_by_a_public_parent_is_reported_once_on_the_parent() {
    let old = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "public", None, &[]),
        sym("p.B.f", "field", "public", Some("p.B"), &[]),
    ]);
    let new = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "public", None, &[]),
    ]);
    assert!(run(&SuperclassFieldRemoved, &old, &new).is_empty());
    assert_eq!(
        reported(&run(&FieldDeclarationRemoved, &old, &new)),
        ["p.B.f"]
    );
}

#[test]
fn a_static_field_that_hides_a_superclass_static_field_is_reported() {
    let old = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "public", None, &[]),
        sym("p.B.f", "field", "public", Some("p.B"), &["static"]),
    ]);
    let new = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "public", None, &[]),
        sym("p.B.f", "field", "public", Some("p.B"), &["static"]),
        sym("p.C.f", "field", "public", Some(C), &["static"]),
    ]);
    assert_eq!(
        reported(&run(&FieldStaticOverridesStatic, &old, &new)),
        ["p.C.f"]
    );
}

#[test]
fn a_static_field_the_class_already_had_is_not_reported() {
    let old = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "public", None, &[]),
        sym("p.B.f", "field", "public", Some("p.B"), &["static"]),
        sym("p.C.f", "field", "public", Some(C), &["static"]),
    ]);
    assert!(run(&FieldStaticOverridesStatic, &old, &old).is_empty());
}

#[test]
fn a_lost_inherited_method_reports_the_member_on_the_container() {
    let old = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "internal", None, &[]),
        sym("p.B#m()", "method", "public", Some("p.B"), &[]),
    ]);
    let new = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "internal", None, &[]),
    ]);
    let found = run(&SuperclassMethodRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::MemberUninherited);
    assert_eq!(facts.owner.as_deref(), Some(C));
    assert_eq!(facts.kind, "method");
    assert_eq!(facts.name, "m");
}

#[test]
fn a_lost_inherited_field_reports_the_member_on_the_container() {
    let old = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "internal", None, &[]),
        sym("p.B.f", "field", "public", Some("p.B"), &[]),
    ]);
    let new = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "internal", None, &[]),
    ]);
    let found = run(&SuperclassFieldRemoved, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::MemberUninherited);
    assert_eq!(facts.owner.as_deref(), Some(C));
    assert_eq!(facts.kind, "field");
    assert_eq!(facts.name, "f");
}

#[test]
fn a_static_field_that_hides_a_superclass_field_reports_the_field_and_its_class() {
    let old = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "public", None, &[]),
        sym("p.B.f", "field", "public", Some("p.B"), &["static"]),
    ]);
    let new = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "public", None, &[]),
        sym("p.B.f", "field", "public", Some("p.B"), &["static"]),
        sym("p.C.f", "field", "public", Some(C), &["static"]),
    ]);
    let found = run(&FieldStaticOverridesStatic, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::MemberMadeAmbiguous);
    assert_eq!(facts.owner.as_deref(), Some(C));
    assert_eq!(facts.kind, "field");
    assert_eq!(facts.name, "f");
}

#[test]
fn a_method_lost_by_a_package_private_parent_is_reported_on_each_subclass_and_nowhere_else() {
    let old = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "internal", None, &[]),
        sym("p.B#m()", "method", "public", Some("p.B"), &[]),
    ]);
    let new = snapshot(vec![
        with_base(container("public")),
        sym("p.B", "class", "internal", None, &[]),
    ]);
    assert_eq!(
        run_all(&old, &new),
        [("SUPERCLASS_METHOD_REMOVED".to_string(), C.to_string())]
    );
}

#[test]
fn a_method_lost_by_a_public_parent_is_not_reported_again_for_each_subclass() {
    let types = |lost: bool| {
        let mut out = vec![
            with_base(container("public")),
            sym("p.B", "class", "public", None, &[]),
        ];
        if !lost {
            out.push(sym("p.B#m()", "method", "public", Some("p.B"), &[]));
        }
        out
    };
    let found = run_all(&snapshot(types(false)), &snapshot(types(true)));
    assert_eq!(
        found,
        [(
            "METHOD_DECLARATION_REMOVED".to_string(),
            "p.B#m()".to_string()
        )]
    );
}
