use super::*;
use crate::dart::html::entries::entry;

fn named(kind: &'static str, name: &str) -> Entry<Obj> {
    let mut o = Obj::new();
    o.insert("name".into(), json!(name));
    entry(kind, o)
}

#[test]
fn declaration_members_are_filed_under_their_lists() {
    let mut root = Obj::new();
    let mut d = named("class", "A");
    d.members = vec![named("method", "m"), named("constant", "c")];
    d.extra.insert("exportedAs".into(), json!("A"));
    place(&mut root, d, &mut MemberSource::new());
    let a = &root["classes"][0];
    assert_eq!(a["methods"][0]["name"], "m");
    assert_eq!(a["constants"][0]["name"], "c");
    assert_eq!(a["exportedAs"], "A");
}

#[test]
fn library_members_go_to_the_root() {
    let mut root = Obj::new();
    place(&mut root, named("function", "f"), &mut MemberSource::new());
    assert_eq!(root["functions"][0]["name"], "f");
}

#[test]
fn first_member_page_wins() {
    let mut root = Obj::new();
    let mut src = MemberSource::new();
    for (anns, factory) in [(json!(["a"]), true), (json!(["b"]), false)] {
        let mut e = named("member", "m");
        e.extra.insert("owner".into(), json!("A"));
        e.extra.insert("annotations".into(), anns);
        e.extra.insert("factory".into(), json!(factory));
        place(&mut root, e, &mut src);
    }
    assert_eq!(
        src[&("A".into(), "m".into())],
        (vec!["a".to_string()], true)
    );
}
