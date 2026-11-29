//! TypeScript parser tests: json misc.

use crate::common::*;
use super_ast::model::*;
use super_ast::typescript::parser::adapt;

#[test]
fn real_package_sample() {
    let s = adapt(ESLINT).unwrap();
    assert_eq!(s.symbols.len(), 1);
    let d = &s.symbols[0];
    assert_eq!((d.id.as_str(), d.kind), ("default", Kind::Constant));
    let t = d.ty.as_ref().unwrap();
    assert_eq!(
        (t.text.as_str(), t.origin),
        ("ESLint.Plugin", Origin::External)
    );
    assert_eq!(d.ext["value_elided"], true);
}

#[test]
fn raw_typedoc_fields_are_kept_in_ext() {
    let s = adapt(PROBE).unwrap();
    let c = sym(&s, "Impl");
    assert_eq!(c.ext["variant"], "declaration");
    assert!(c.ext["kind"].is_number() && c.ext["sources"][0]["line"].is_number());
    assert!(s.symbols[0].ext["typedoc_root"]["schemaVersion"].is_string());
}

#[test]
fn rejects_bad_input() {
    assert!(adapt("not json").is_err());
    assert!(adapt("[]").is_err());
    assert!(
        adapt("{}")
            .unwrap_err()
            .to_string()
            .contains("schemaVersion")
    );
    let e = adapt(r#"{"schemaVersion":"3.0","name":"x"}"#).unwrap_err();
    assert!(e.to_string().contains("unsupported"));
}

#[test]
fn location_is_repo_relative_from_first_source() {
    let input = r#"{"schemaVersion":"2.0","name":"p","packageName":"p","kind":1,
      "symbolIdMap":{"0":{"packageName":"p","packagePath":"src/index.ts","qualifiedName":""}},
      "children":[{"id":9,"name":"publish","kind":64,"variant":"declaration","flags":{},
        "sources":[{"fileName":"index.ts","line":204,"character":22}],
        "signatures":[{"id":10,"name":"publish","kind":4096,"variant":"signature","flags":{},
          "type":{"type":"intrinsic","name":"void"}}]}]}"#;
    let s = adapt(input).unwrap();
    let l = s.symbols[0].location.as_ref().unwrap();
    assert_eq!((l.file.as_str(), l.line), ("src/index.ts", 204));
}

#[test]
fn location_filled_for_probe_symbols() {
    let s = adapt(PROBE).unwrap();
    assert!(s.symbols.iter().filter(|x| x.location.is_some()).count() > 0);
    assert!(s.symbols.iter().all(|x| {
        x.location
            .as_ref()
            .is_none_or(|l| !l.file.starts_with('/') && l.line > 0)
    }));
}
