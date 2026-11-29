//! TypeScript parser tests: json origin.

use super_ast::model::*;
use super_ast::typescript::parser::adapt;

#[test]
fn own_package_types_missing_from_dump_are_internal_without_target() {
    let input = r#"{"schemaVersion":"2.0","packageName":"pkg","name":"pkg","children":[
        {"id":1,"name":"run","kind":64,"flags":{},"signatures":[{"id":2,"name":"run","kind":4096,"flags":{},
          "parameters":[
            {"id":3,"name":"req","kind":32768,"flags":{},"type":{"type":"reference","target":99,"name":"Request","package":"pkg"}},
            {"id":4,"name":"m","kind":32768,"flags":{},"type":{"type":"reference","name":"Missing","target":{"packageName":"","packagePath":"src/missing.ts","qualifiedName":"Missing"}}}],
          "type":{"type":"reference","name":"Gone","target":{"packageName":"pkg","packagePath":"src/gone.ts","qualifiedName":"Gone"}}}]}]}"#;
    let s = adapt(input).unwrap();
    let sig = s
        .symbols
        .iter()
        .find(|x| x.name == "run")
        .unwrap()
        .signature
        .clone()
        .unwrap();
    for t in [&sig.params[0].ty, &sig.params[1].ty] {
        let t = t.as_ref().unwrap();
        assert_eq!(
            (t.origin, t.target.as_deref()),
            (Origin::Internal, None),
            "{}",
            t.text
        );
    }
    let r = sig.returns.unwrap();
    assert_eq!((r.origin, r.target.as_deref()), (Origin::Internal, None));
}

#[test]
fn builtin_and_foreign_types_are_not_internal() {
    let input = r#"{"schemaVersion":"2.0","packageName":"pkg","name":"pkg","children":[
        {"id":1,"name":"run","kind":64,"flags":{},"signatures":[{"id":2,"name":"run","kind":4096,"flags":{},
          "parameters":[
            {"id":3,"name":"p","kind":32768,"flags":{},"type":{"type":"reference","name":"Promise","target":-1,"package":"typescript"}},
            {"id":4,"name":"f","kind":32768,"flags":{},"type":{"type":"reference","name":"Foo","target":{"packageName":"left-pad","packagePath":"index.d.ts","qualifiedName":"Foo"}}}],
          "type":{"type":"intrinsic","name":"string"}}]}]}"#;
    let s = adapt(input).unwrap();
    let sig = s
        .symbols
        .iter()
        .find(|x| x.name == "run")
        .unwrap()
        .signature
        .clone()
        .unwrap();
    assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::Builtin);
    let foreign = sig.params[1].ty.as_ref().unwrap();
    assert_eq!(
        (foreign.origin, foreign.target.as_deref()),
        (Origin::External, None)
    );
    assert_eq!(sig.returns.unwrap().origin, Origin::Builtin);
}

#[test]
fn unknown_type_nodes_are_reported() {
    let input = r#"{"schemaVersion":"2.0","name":"p","children":[
        {"id":1,"name":"T","kind":2097152,"flags":{},"type":{"type":"weird"}}]}"#;
    let s = adapt(input).unwrap();
    assert_eq!(s.symbols.len(), 1);
    assert_eq!(s.unresolved.len(), 1);
    assert_eq!(s.unresolved[0].symbol.as_deref(), Some("T"));
}
