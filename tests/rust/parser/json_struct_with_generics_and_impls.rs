//! json parser tests: struct_with_generics_and_impls.

use crate::common::*;
use serde_json::json;
use super_ast::model::{Kind, Origin, Visibility};

#[test]
fn struct_with_generics_and_impls() {
    let s = snap();
    let p = get(&s, "sample_api::shapes::Point");
    assert_eq!(p.kind, Kind::Struct);
    assert_eq!(p.parent.as_deref(), Some("sample_api::shapes"));
    assert_eq!(p.visibility, Visibility::Public);
    assert_eq!(p.docs.as_deref(), Some("A point."));
    assert_eq!(p.type_params.len(), 1);
    let t = &p.type_params[0];
    assert_eq!(t.name, "T");
    assert_eq!(t.bounds.len(), 1);
    assert_eq!(t.bounds[0].text, "Copy");
    assert_eq!(t.bounds[0].origin, Origin::Builtin);
    assert_eq!(t.bounds[0].target.as_deref(), Some("core::marker::Copy"));
    assert_eq!(t.default.as_ref().unwrap().text, "f64");
    let rels: Vec<(&str, &str)> = p
        .supertypes
        .iter()
        .map(|x| (x.relation.as_str(), x.ty.text.as_str()))
        .collect();
    assert_eq!(
        rels,
        vec![
            ("implements", "Clone"),
            ("implements", "Debug"),
            ("implements", "PartialEq"),
            ("implements", "StructuralPartialEq"),
        ]
    );
    assert_eq!(p.ext["has_stripped_fields"], json!(true));
    assert_eq!(p.ext["fields"], json!(["x", "z"]));
    let impls = p.ext["trait_impls"].as_array().unwrap();
    assert_eq!(impls.len(), 4);
    let clone = impls.iter().find(|i| i["trait"] == "Clone").unwrap();
    assert_eq!(clone["derived"], json!(true));
    assert_eq!(clone["generics"], json!("<T: clone::Clone + Copy>"));
    assert_eq!(
        p.ext["reexported_as"],
        json!(["sample_api::P", "sample_api::Point"])
    );
    let z = get(&s, "sample_api::shapes::Point.z");
    assert_eq!(z.kind, Kind::Field);
    let zt = z.ty.as_ref().unwrap();
    assert_eq!(zt.text, "Option<T>");
    assert_eq!(zt.nullable, Some(true));
    assert_eq!(zt.args[0].text, "T");
    assert!(
        s.symbols
            .iter()
            .all(|x| x.id != "sample_api::shapes::Point.y")
    );
}
