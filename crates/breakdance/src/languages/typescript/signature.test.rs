//! Unit tests for `signature`, kept beside the code they check.

use super::*;

fn ty(p: &Param) -> Option<&str> {
    p.ty.as_ref().map(|t| t.text.as_str())
}

#[test]
fn html_signature_text_gives_names_optionality_rest_and_types() {
    let s = SigText::parse("greet(name: string, opts?: { loud?: boolean }): string");
    let ps = s.params.as_ref().unwrap();
    assert_eq!(ps.len(), 2);
    assert!(!ps[0].optional && ty(&ps[0]) == Some("string"));
    assert!(ps[1].optional && ty(&ps[1]) == Some("{ loud?: boolean }"));
    assert_eq!(s.ty.as_deref(), Some("string"));

    let s = SigText::parse("old(a?: number, ...rest: string[]): void");
    let ps = s.params.unwrap();
    assert!(ps[0].optional && ps[0].kind == ParamKind::Positional);
    assert!(ps[1].kind == ParamKind::Variadic && ty(&ps[1]) == Some("string[]"));

    let s = SigText::parse("handler(req: Request, cb?: () => void): void");
    let ps = s.params.unwrap();
    assert_eq!(ps.len(), 2);
    assert_eq!(ty(&ps[1]), Some("() => void"));
    assert_eq!(s.ty.as_deref(), Some("void"));

    let s = SigText::parse("count: number = 0");
    assert_eq!(
        (s.ty.as_deref(), s.value.as_deref()),
        (Some("number"), Some("0"))
    );
    assert!(s.params.is_none());
    assert!(SigText::parse("host?: string").optional);

    let s = SigText::parse("[key: string]: unknown");
    assert_eq!(s.index_key.as_deref(), Some("key: string"));
    assert_eq!(s.ty.as_deref(), Some("unknown"));

    assert_eq!(
        SigText::parse("get name(): string").ty.as_deref(),
        Some("string")
    );
    let setter = SigText::parse("set name(v: string)");
    assert_eq!(setter.params.unwrap().len(), 1);
    assert!(setter.ty.is_none());

    let s = SigText::parse("identity<T extends object>(value: T): T");
    assert_eq!(s.tparams.as_deref(), Some("<T extends object>"));
    let s = SigText::parse("new Base<T>(value: T): Base<T>");
    assert_eq!(s.ty.as_deref(), Some("Base<T>"));
}

#[test]
fn html_type_parameters_keep_bounds_and_defaults() {
    let tp = SigText::parse("f<T extends object = {}, U>()").type_params();
    assert_eq!(tp.len(), 2);
    assert_eq!(tp[0].name, "T");
    assert_eq!(tp[0].bounds[0].text, "object");
    assert_eq!(tp[0].default.as_ref().unwrap().text, "{}");
    assert_eq!(tp[1].name, "U");
    assert!(tp[1].bounds.is_empty() && tp[1].default.is_none());
}

#[test]
fn a_callable_key_spells_rest_markers_and_types_without_spaces() {
    let s = SigText::parse("f(a: Map<string, number>, b, ...c: T[]): void");
    assert_eq!(s.key(), "Map<string,number>,any,...T[]");
    assert!(s.value.is_none());
    assert_eq!(SigText::parse("x: number = 0").key(), "");
}

#[test]
fn a_declared_list_keeps_the_bounds_and_defaults_after_the_name() {
    let list = SigText::declared_list("interface Box<T extends object = {}> {", "Box");
    assert_eq!(list.as_deref(), Some("<T extends object = {}>"));
}

#[test]
fn a_declared_list_ignores_a_list_after_another_name() {
    let text = "class Store extends Base<T> implements Iterable<T> {";
    assert_eq!(SigText::declared_list(text, "Store"), None);
}

#[test]
fn a_declared_list_is_none_for_a_name_without_a_list() {
    assert_eq!(SigText::declared_list("class Store {", "Store"), None);
}

#[test]
fn a_type_alias_declaration_gives_its_parameters_and_its_aliased_type() {
    let s = SigText::parse("type Box<T extends object = {}> = { value: T; }");
    assert_eq!(s.tparams.as_deref(), Some("<T extends object = {}>"));
    assert_eq!(s.ty.as_deref(), Some("{ value: T; }"));
    assert!(s.params.is_none());
    let plain = SigText::parse("type Mode = { a: string; }");
    assert_eq!(plain.ty.as_deref(), Some("{ a: string; }"));
    assert!(plain.tparams.is_none());
}
