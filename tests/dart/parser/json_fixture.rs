//! JSON fixture: a fully checked class.

use crate::common::*;
use serde_json::json;
use super_ast::dart::parser::adapt;
use super_ast::model::*;

#[test]
fn fixture_class_fully_checked() {
    let s = adapt(FIX).unwrap();
    let a = get(&s, "package:fx/fx.dart#A");
    assert_eq!(a.type_params.len(), 2);
    assert_eq!(a.type_params[0].bounds[0].text, "num");
    assert!(a.type_params[1].bounds.is_empty());
    let d = a.deprecated.as_ref().unwrap();
    assert_eq!(d.message.as_deref(), Some("use B"));
    assert_eq!(a.docs.as_deref(), Some("Doc."));
    assert_eq!(a.supertypes[0].relation, "implements");
    assert_eq!(a.supertypes[0].ty.args[0].text, "A<T, U>");
    assert_eq!(a.supertypes[0].ty.args[0].origin, Origin::Internal);
    assert_eq!(a.supertypes[0].ty.args[0].args[0].origin, Origin::TypeParam);
    assert_eq!(a.supertypes[0].ty.args[0].args[1].origin, Origin::TypeParam);
    assert_eq!(a.supertypes[1].relation, "with");
    assert_eq!(a.ext["declaredIn"], json!("package:fx/src/a.dart"));
    assert_eq!(get(&s, "package:fx/fx.dart#A.z").kind, Kind::Field);
    assert!(!s.symbols.iter().any(|x| x.id == "package:fx/fx.dart#A.z="));
    let g = get(&s, "package:fx/fx.dart#A.g");
    assert_eq!(g.kind, Kind::Property);
    assert!(
        get(&s, "package:fx/fx.dart#A.g=")
            .modifiers
            .contains(&"set".to_string())
    );
    assert_eq!(get(&s, "package:fx/fx.dart#A.k").kind, Kind::Constant);
    let c = get(&s, "package:fx/fx.dart#A.new");
    let p = &c.signature.as_ref().unwrap().params;
    assert_eq!((p[0].kind, p[0].optional), (ParamKind::Positional, false));
    assert_eq!((p[1].kind, p[1].optional), (ParamKind::KeywordOnly, false));
    assert_eq!(
        (p[2].kind, p[2].optional, p[2].default.as_deref()),
        (ParamKind::KeywordOnly, true, Some("3"))
    );
    assert_eq!(c.ext["paramFlags"]["x"], json!(["initializingFormal"]));
    let n = get(&s, "package:fx/fx.dart#A.named");
    let q = &n.signature.as_ref().unwrap().params[0];
    assert_eq!(
        (
            q.optional,
            q.default.as_deref(),
            q.ty.as_ref().unwrap().nullable
        ),
        (true, Some("4"), Some(true))
    );
    assert!(
        get(&s, "package:fx/fx.dart#A.f")
            .modifiers
            .contains(&"factory".to_string())
    );
    assert_eq!(
        get(&s, "package:fx/fx.dart#S.new").ext["implicit"],
        json!(true)
    );
}
