//! Qualified parameter types, constant values and the parameter list of a method page.

use crate::common::*;
use crate::html_pages::{consts, shapes};
use breakdance::languages::java::parser::adapt_html;
use breakdance::model::*;

#[test]
fn deprecation_message_and_qualified_parameter_types() {
    let page = shapes();
    let s = adapt_html(&[&page]).unwrap();
    let legacy = get(
        &s,
        "demo.Shapes#legacy(int,demo.Shapes.Map2,java.util.Map.Entry,Widget)",
    );
    assert_eq!(
        legacy.deprecated.as_ref().unwrap().message.as_deref(),
        Some("use area(double) instead")
    );
    let params = &legacy.signature.as_ref().unwrap().params;
    let ty = |i: usize| params[i].ty.as_ref().unwrap();
    assert_eq!(ty(1).text, "demo.Shapes.Map2<T,? super java.lang.Integer>");
    assert_eq!(ty(1).origin, Origin::Internal);
    assert_eq!(ty(2).text, "java.util.Map.Entry<K,V>");
    assert_eq!(ty(3).text, "Widget");
    assert!(omits(legacy).contains(&"unlinked_type".to_string()));
    assert!(!omits(get(&s, "demo.Shapes#area(double)")).contains(&"unlinked_type".to_string()));
}

#[test]
fn constant_values_page_gives_constants_and_undoes_the_literal() {
    let page = shapes();
    let consts = consts();
    let s = adapt_html(&[page.as_str(), consts.as_str()]).unwrap();
    let big = get(&s, "demo.Shapes#BIG");
    assert_eq!(big.kind, Kind::Constant);
    assert_eq!(big.value.as_deref(), Some("10"));
    let dc = get(&s, "demo.Shapes#DEFAULT_COUNT");
    assert_eq!(dc.kind, Kind::Constant);
    assert_eq!(dc.value.as_deref(), Some("3"));
    assert!(!omits(dc).contains(&"constant_values".to_string()));
    let s = adapt_html(&[page.as_str()]).unwrap();
    let dc = get(&s, "demo.Shapes#DEFAULT_COUNT");
    assert_eq!(dc.kind, Kind::Field);
    assert!(omits(dc).contains(&"constant_values".to_string()));
}
