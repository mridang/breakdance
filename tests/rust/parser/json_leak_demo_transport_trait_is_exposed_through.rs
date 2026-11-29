//! json parser tests: leak_demo_transport_trait_is_exposed_through_new, rejects_bad_input.

use crate::common::*;
use super_ast::model::{Kind, Visibility};
use super_ast::rust::adapt;

#[test]
fn leak_demo_transport_trait_is_exposed_through_new() {
    let s = adapt(LEAK).unwrap();
    let t = get(&s, "demo_lib::Transport");
    assert_eq!((t.kind, t.visibility), (Kind::Trait, Visibility::Public));
    let new = get(&s, "demo_lib::Client::new");
    assert!(
        all_refs(new)
            .iter()
            .any(|r| r.target.as_deref() == Some("demo_lib::Transport"))
    );
}

#[test]
fn rejects_bad_input() {
    let e = adapt("not json").unwrap_err().to_string();
    assert!(e.contains("not valid JSON"), "{e}");
    let e = adapt("[]").unwrap_err().to_string();
    assert!(e.contains("object"), "{e}");
    let e = adapt(r#"{"format_version": 60}"#).unwrap_err().to_string();
    assert!(e.contains("60") && e.contains("61"), "{e}");
    let e = adapt(r#"{"root": 0}"#).unwrap_err().to_string();
    assert!(e.contains("format_version"), "{e}");
    let e = adapt(r#"{"format_version": 61, "root": 0, "index": {}, "paths": {}}"#)
        .unwrap_err()
        .to_string();
    assert!(e.contains("root"), "{e}");
}
