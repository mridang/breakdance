//! Members a class loses from its superclass, reported on the class.

use super::builders::*;
use super::support::*;
use super_ast::languages::java::rules::method_declaration_removed::MethodDeclarationRemoved;
use super_ast::languages::java::rules::superclass_field_removed::SuperclassFieldRemoved;
use super_ast::languages::java::rules::superclass_method_removed::SuperclassMethodRemoved;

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
    let superclass = run(&SuperclassMethodRemoved, &old, &new);
    assert_eq!(reported(&superclass), [C]);
    assert_eq!(
        reported(&run(&MethodDeclarationRemoved, &old, &new)),
        ["p.B#m()"]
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
    assert_eq!(reported(&run(&SuperclassFieldRemoved, &old, &new)), [C]);
}
