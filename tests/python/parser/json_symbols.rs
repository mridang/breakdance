//! Symbol counts, dataclass and abstract members, modifiers and visibility read from the Griffe JSON sample.

use crate::common::*;
use super_ast::model::*;

#[test]
fn counts_and_determinism() {
    let s = snap();
    assert_eq!(s.package, "zitadel_client");
    assert_eq!(s.language, "python");
    assert_eq!(s.source.tool, "griffe");
    let count = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
    assert_eq!(s.symbols.len(), 54);
    assert_eq!(count(Kind::Package), 7);
    assert_eq!(count(Kind::Class), 4);
    assert_eq!(count(Kind::Protocol), 1);
    assert_eq!(count(Kind::Other), 23);
    assert_eq!(s.unresolved.len(), 3);
    let ids: Vec<&String> = s.symbols.iter().map(|x| &x.id).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted);
    assert_eq!(s, snap());
}

#[test]
fn dataclass_init_is_fully_mapped() {
    let s = snap();
    let c = get(&s, "zitadel_client.configuration.Configuration.__init__");
    assert_eq!(c.kind, Kind::Constructor);
    let sig = c.signature.as_ref().unwrap();
    assert_eq!(sig.params.len(), 2);
    let p = &sig.params[0];
    assert_eq!(p.name, "base_url");
    assert_eq!(p.kind, ParamKind::Positional);
    assert!(p.optional);
    assert_eq!(p.default.as_deref(), Some("'https://zitadel.com'"));
    let t = p.ty.as_ref().unwrap();
    assert_eq!((t.text.as_str(), t.origin), ("str", Origin::Builtin));
    let h = sig.params[1].ty.as_ref().unwrap();
    assert_eq!(h.text, "Mapping[str, str]");
    assert_eq!(h.origin, Origin::Builtin);
    assert_eq!(h.args.len(), 2);
    assert_eq!(h.args[0].text, "str");
    assert_eq!(sig.returns.as_ref().unwrap().text, "None");
}
