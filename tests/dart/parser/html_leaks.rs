//! HTML leak demo: the dartdoc pages agree with the JSON dump.

use crate::common::*;
use serde_json::json;
use super_ast::dart::parser::adapt;
use super_ast::model::*;

#[test]
fn html_leaks_survive() {
    let s = html_snap();
    assert_eq!(s.package, "demo_lib");
    assert!(s.source.tool.starts_with("dartdoc-html"));
    let p = get(&s, &format!("{LIB}#_Internals"));
    assert_eq!((p.kind, p.visibility), (Kind::Class, Visibility::Private));
    assert_eq!(p.ext["exported"], json!(false));
    let peek = ret_of(&s, &format!("{LIB}#Client.peek"));
    assert_eq!(peek.text, "_Internals");
    assert_eq!(peek.origin, Origin::Internal);
    assert_eq!(
        peek.target.as_deref(),
        Some(format!("{LIB}#_Internals").as_str())
    );
    let hidden = ret_of(&s, &format!("{LIB}#Client.hidden"));
    assert_eq!(
        (hidden.text.as_str(), hidden.origin),
        ("Hidden", Origin::Unknown)
    );
    let headers = ret_of(&s, &format!("{LIB}#Client.headers"));
    assert_eq!(
        (headers.text.as_str(), headers.origin),
        ("Headers", Origin::Unknown)
    );
    assert!(s.unresolved.iter().any(|u| u.reason.contains("`Hidden`")));
    assert_eq!(get(&s, &format!("{LIB}#Transport")).kind, Kind::Interface);
    let fetch = ret_of(&s, &format!("{LIB}#Client.fetch"));
    assert_eq!(
        fetch.target.as_deref(),
        Some(format!("{LIB}#Response").as_str())
    );
    let send = ret_of(&s, &format!("{LIB}#Transport.send"));
    assert_eq!(
        (send.text.as_str(), send.origin),
        ("Future<Response>", Origin::Builtin)
    );
    assert_eq!(send.args[0].origin, Origin::Internal);
}

#[test]
fn html_matches_the_json_dump_for_what_it_shows() {
    let (h, j) = (html_snap(), adapt(LEAK).unwrap());
    for sym in &h.symbols {
        let other = get(&j, &sym.id);
        assert_eq!(sym.kind, other.kind, "{}", sym.id);
        assert_eq!(sym.visibility, other.visibility, "{}", sym.id);
        if sym.ext.get("exported") != Some(&json!(false)) {
            assert_eq!(sym.docs, other.docs, "{}", sym.id);
        }
        let (a, b) = (sym.signature.as_ref(), other.signature.as_ref());
        assert_eq!(
            a.map(|x| x
                .params
                .iter()
                .map(|p| (&p.name, &p.kind))
                .collect::<Vec<_>>()),
            b.map(|x| x
                .params
                .iter()
                .map(|p| (&p.name, &p.kind))
                .collect::<Vec<_>>()),
            "{}",
            sym.id
        );
    }
}
