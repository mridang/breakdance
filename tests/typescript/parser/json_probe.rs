//! TypeScript parser tests: json probe.

use crate::common::*;
use super_ast::model::*;
use super_ast::typescript::parser::adapt;

#[test]
fn probe_counts_and_determinism() {
    let s = adapt(PROBE).unwrap();
    assert_eq!(s.symbols.len(), 76);
    assert!(s.unresolved.is_empty());
    assert_eq!(s.language, "typescript");
    assert_eq!(s.package, "@mridang/eslint-defaults");
    assert_eq!(s.source.format_version.as_deref(), Some("2.0"));
    let ids: Vec<_> = s.symbols.iter().map(|x| x.id.clone()).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(ids, sorted);
    assert_eq!(s, adapt(PROBE).unwrap());
    assert!(ids.iter().all(|i| !i.contains("__type")));
    let count = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
    assert_eq!(count(Kind::Class), 6);
    assert_eq!(count(Kind::Interface), 5);
    assert_eq!(count(Kind::Enum), 4);
}

#[test]
fn class_impl_is_fully_mapped() {
    let s = adapt(PROBE).unwrap();
    let c = sym(&s, "Impl");
    assert_eq!(c.kind, Kind::Class);
    assert_eq!(
        c.deprecated.as_ref().and_then(|d| d.message.as_deref()),
        Some("use B")
    );
    let rels: Vec<_> = c
        .supertypes
        .iter()
        .map(|t| (t.relation.as_str(), t.ty.text.as_str()))
        .collect();
    assert_eq!(
        rels,
        [
            ("extends", "Base<number>"),
            ("implements", "Iterable<number>")
        ]
    );
    assert_eq!(c.supertypes[0].ty.origin, Origin::Internal);
    assert_eq!(c.supertypes[0].ty.target.as_deref(), Some("Base"));
    assert_eq!(c.supertypes[1].ty.origin, Origin::Builtin);

    let ctor = sym(&s, "Impl#constructor(string,number,...string[])");
    assert_eq!(ctor.kind, Kind::Constructor);
    assert_eq!(ctor.parent.as_deref(), Some("Impl"));
    let sig = ctor.signature.as_ref().unwrap();
    let ps: Vec<_> = sig
        .params
        .iter()
        .map(|p| {
            (
                p.name.as_str(),
                p.ty.as_ref().unwrap().text.as_str(),
                p.optional,
                p.kind,
            )
        })
        .collect();
    assert_eq!(
        ps,
        [
            ("name", "string", false, ParamKind::Positional),
            ("opt", "number", true, ParamKind::Positional),
            ("rest", "string[]", false, ParamKind::Variadic),
        ]
    );
    assert_eq!(
        sig.returns.as_ref().unwrap().target.as_deref(),
        Some("Impl")
    );
}
