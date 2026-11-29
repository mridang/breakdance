//! JSON fields: accessor dedupe, unresolved references and ext keeping.

use crate::common::*;
use super_ast::dart::parser::adapt;
use super_ast::model::*;

#[test]
fn core_fields_not_duplicated_by_accessors() {
    let s = adapt(CORE).unwrap();
    let id = "package:testcontainers_core/testcontainers_core.dart#BytesTransferable";
    let c = get(&s, id);
    assert_eq!(c.kind, Kind::Class);
    assert_eq!(c.visibility, Visibility::Public);
    assert_eq!(c.supertypes[0].relation, "extends");
    assert_eq!(c.supertypes[0].ty.origin, Origin::Unknown);
    assert!(c.docs.as_ref().unwrap().starts_with("Wraps raw bytes"));
    assert!(
        s.symbols
            .iter()
            .any(|x| x.annotations.iter().any(|a| a == "immutable"))
    );
    let f = get(&s, &format!("{id}.bytes"));
    assert_eq!(f.kind, Kind::Field);
    assert_eq!(f.ty.as_ref().unwrap().text, "Uint8List");
    assert_eq!(f.ty.as_ref().unwrap().origin, Origin::Builtin);
    assert_eq!(f.ty.as_ref().unwrap().nullable, Some(false));
    assert!(f.modifiers.contains(&"final".to_string()));
    assert_eq!(
        s.symbols
            .iter()
            .filter(|x| x.name == "bytes" && x.parent.as_deref() == Some(id))
            .count(),
        1
    );
    let ctor = get(&s, &format!("{id}.new"));
    assert_eq!(ctor.kind, Kind::Constructor);
    assert_eq!(ctor.signature.as_ref().unwrap().params[0].name, "bytes");
}

#[test]
fn core_undeclared_refs_stay_unknown_and_builtin_stays_builtin() {
    let s = adapt(CORE).unwrap();
    let c = get(
        &s,
        "package:testcontainers_core/testcontainers_core.dart#CompositeWaitStrategy",
    );
    let sup = &c.supertypes[0].ty;
    assert_eq!(
        (sup.text.as_str(), sup.origin, sup.target.clone()),
        ("WaitStrategy", Origin::Unknown, None)
    );
    let f = get(
        &s,
        "package:testcontainers_core/testcontainers_core.dart#BytesTransferable.bytes",
    );
    assert_eq!(f.ty.as_ref().unwrap().origin, Origin::Builtin);
}

#[test]
fn json_fields_without_a_slot_are_kept_in_ext() {
    let s = adapt(CORE).unwrap();
    let d = s
        .symbols
        .iter()
        .find(|x| x.ext.contains_key("doc"))
        .unwrap();
    assert!(d.ext["doc"].as_str().unwrap().starts_with("///"));
    let p = s
        .symbols
        .iter()
        .find(|x| x.ext.contains_key("parameters"))
        .unwrap();
    assert!(p.ext["parameters"][0].get("kind").is_some());
    let leak = adapt(LEAK).unwrap();
    assert!(leak.symbols[0].ext["referencedTypes"].is_object());
}

#[test]
fn protected_and_private() {
    let j = r#"{"package":"p","entry":"lib/p.dart","classes":[{"name":"C","exportedAs":"C",
          "methods":[{"name":"a","annotations":["protected"],"returnType":"void","parameters":[]},
          {"name":"_b","returnType":"void","parameters":[]},
          {"name":"c","annotations":["visibleForTesting"],"returnType":"void","parameters":[{"name":"x","kind":"weird"}]}]}]}"#;
    let s = adapt(j).unwrap();
    assert_eq!(
        get(&s, "package:p/p.dart#C.a").visibility,
        Visibility::Protected
    );
    assert_eq!(
        get(&s, "package:p/p.dart#C._b").visibility,
        Visibility::Private
    );
    assert!(get(&s, "package:p/p.dart#C.c").internal);
    assert_eq!(s.unresolved.len(), 1);
}
