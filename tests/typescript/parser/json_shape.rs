//! TypeScript parser tests: json shape.

use crate::common::*;
use super_ast::model::*;
use super_ast::typescript::parser::adapt;

#[test]
fn visibility_modifiers_and_inheritance() {
    let s = adapt(PROBE).unwrap();
    assert_eq!(sym(&s, "Base#hidden").visibility, Visibility::Private);
    assert_eq!(sym(&s, "Base#secret").visibility, Visibility::Protected);
    assert_eq!(sym(&s, "Base#id").modifiers, ["readonly"]);
    assert_eq!(sym(&s, "Base#id").value.as_deref(), Some("'x'"));
    assert_eq!(sym(&s, "Base").modifiers, ["abstract"]);
    assert_eq!(sym(&s, "Base#run(T)").modifiers, ["abstract"]);
    assert_eq!(sym(&s, "Base.create()").modifiers, ["static"]);
    assert_eq!(sym(&s, "Base").docs.as_deref(), Some("A base."));
    assert_eq!(
        sym(&s, "Base").type_params[0]
            .default
            .as_ref()
            .unwrap()
            .text,
        "string"
    );
    assert_eq!(sym(&s, "Impl#secret").ext["inherited_from"], "Base#secret");
    assert_eq!(
        sym(&s, "Impl#constructor(string,number,...string[])").ext["overwrites"],
        "Base#constructor()"
    );
}

#[test]
fn overloads_accessors_and_interface_signatures() {
    let s = adapt(PROBE).unwrap();
    assert_eq!(
        sym(&s, "ov(string)")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
            .text,
        "string"
    );
    assert_eq!(sym(&s, "ov(number)").kind, Kind::Function);
    assert!(
        s.symbols.iter().any(|x| x.id == "Impl#over(string)")
            && s.symbols.iter().any(|x| x.id == "Impl#over(number)")
    );
    let v = sym(&s, "Impl#v");
    assert_eq!(
        (v.kind, v.ext["accessor"].as_str()),
        (Kind::Property, Some("get/set"))
    );
    assert_eq!(v.ty.as_ref().unwrap().text, "number");
    assert_eq!(sym(&s, "Opts#()(number)").ext["call_signature"], true);
    assert_eq!(
        sym(&s, "Opts#constructor(string)").ext["construct_signature"],
        true
    );
    assert_eq!(
        sym(&s, "Opts#[string]").ty.as_ref().unwrap().text,
        "unknown"
    );
    assert_eq!(sym(&s, "Opts#a").modifiers, ["optional"]);
    assert_eq!(
        sym(&s, "Opts").supertypes[0].ty.text,
        "Record<string, unknown>"
    );
    assert_eq!(sym(&s, "Opts").supertypes[0].ty.origin, Origin::Builtin);
}
