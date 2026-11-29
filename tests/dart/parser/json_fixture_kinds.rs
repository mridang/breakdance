//! JSON fixture: functions, visibility, enums and hidden exports.

use crate::common::*;
use serde_json::json;
use super_ast::dart::parser::adapt;
use super_ast::model::*;

#[test]
fn fixture_function_method_and_visibility() {
    let s = adapt(FIX).unwrap();
    let go = get(&s, "package:fx/fx.dart#A.go");
    assert!(go.modifiers.contains(&"async".to_string()));
    assert_eq!(go.type_params[0].bounds[0].text, "T");
    assert_eq!(go.type_params[0].bounds[0].origin, Origin::TypeParam);
    let sig = go.signature.as_ref().unwrap();
    let ret = &sig.returns.as_ref().unwrap().args[0].args[0];
    assert_eq!((ret.text.as_str(), ret.origin), ("T", Origin::TypeParam));
    assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::TypeParam);
    assert_eq!(sig.params[1].ty.as_ref().unwrap().text, "String?");
    assert!(sig.params[1].optional);
    let top = get(&s, "package:fx/fx.dart#top");
    assert_eq!(top.kind, Kind::Function);
    assert!(top.modifiers.is_empty());
    let h = get(&s, "package:fx/fx.dart#A.hidden");
    assert!(h.internal);
    assert_eq!(h.visibility, Visibility::Public);
}

#[test]
fn fixture_other_kinds_and_hide() {
    let s = adapt(FIX).unwrap();
    assert!(s.symbols.iter().all(|x| x.name != "Hidden"));
    assert_eq!(get(&s, "package:fx/fx.dart#Shown").kind, Kind::Class);
    let sealed = get(&s, "package:fx/fx.dart#S");
    assert!(
        sealed.modifiers.contains(&"sealed".to_string())
            && sealed.modifiers.contains(&"abstract".to_string())
    );
    assert_eq!(get(&s, "package:fx/fx.dart#M").supertypes[0].relation, "on");
    assert_eq!(
        get(&s, "package:fx/fx.dart#E").supertypes[0].ty.text,
        "String"
    );
    let et = get(&s, "package:fx/fx.dart#ET");
    assert_eq!(et.ext["representation"], json!("int"));
    assert_eq!(et.ext["dartKind"], json!("extension_type"));
    assert_eq!(get(&s, "package:fx/fx.dart#ET.v").kind, Kind::Property);
    let en = get(&s, "package:fx/fx.dart#En");
    assert_eq!(en.kind, Kind::Enum);
    let a = get(&s, "package:fx/fx.dart#En.a");
    assert_eq!((a.kind, a.value.as_deref()), (Kind::EnumCase, Some("En()")));
    assert_eq!(
        s.symbols
            .iter()
            .filter(|x| x.name == "a" && x.parent.as_deref() == Some(&en.id))
            .count(),
        1
    );
    assert_eq!(get(&s, "package:fx/fx.dart#En.values").kind, Kind::Property);
    let f = get(&s, "package:fx/fx.dart#F");
    assert_eq!(f.kind, Kind::TypeAlias);
    assert_eq!(f.ty.as_ref().unwrap().text, "void Function(T, {int n})");
    assert_eq!(
        get(&s, "package:fx/fx.dart#cst").ext["topLevelVariable"],
        json!(true)
    );
    assert_eq!(
        get(&s, "package:fx/fx.dart").ext["exports"][0]["hide"][0],
        json!("Hidden")
    );
}
