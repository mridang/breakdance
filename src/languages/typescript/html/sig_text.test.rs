//! Unit tests for `sig_text`, kept beside the private code they check.

use super::*;

#[test]
fn html_signature_text_gives_names_optionality_rest_and_types() {
    let s = SigText::parse("greet(name: string, opts?: { loud?: boolean }): string");
    let ps = s.params.as_ref().unwrap();
    assert_eq!(ps.len(), 2);
    assert!(!ps[0].optional && ps[0].ty.as_deref() == Some("string"));
    assert!(ps[1].optional && ps[1].ty.as_deref() == Some("{ loud?: boolean }"));
    assert_eq!(s.ty.as_deref(), Some("string"));

    let s = SigText::parse("old(a?: number, ...rest: string[]): void");
    let ps = s.params.unwrap();
    assert!(ps[0].optional && !ps[0].rest);
    assert!(ps[1].rest && ps[1].ty.as_deref() == Some("string[]"));

    let s = SigText::parse("handler(req: Request, cb?: () => void): void");
    let ps = s.params.unwrap();
    assert_eq!(ps.len(), 2);
    assert_eq!(ps[1].ty.as_deref(), Some("() => void"));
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
