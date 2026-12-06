//! Parser tests for the .NET adapter.

use crate::common::parser::*;
use breakdance::model::*;

#[test]
fn html_generic_type_members_come_from_the_page() {
    let s = html_snapshot(&[REPO_PAGE]);
    assert_eq!(s.source.format_version.as_deref(), Some("docfx-html"));
    let repo = get(&s, "Rich.Repo`1");
    assert_eq!(repo.kind, Kind::Class);
    assert_eq!(repo.modifiers, vec!["abstract"]);
    assert_eq!(repo.type_params[0].name, "T");
    assert_eq!(repo.ext.get("source"), Some(&serde_json::json!("html")));
    assert_eq!(repo.supertypes[0].relation, "implements");
    assert_eq!(repo.supertypes[0].ty.origin, Origin::Internal);
    let create = get(&s, "Rich.Repo`1#Create(System.String,System.Int32[])");
    assert!(create.modifiers.contains(&"static".to_string()));
    let sig = create.signature.as_ref().unwrap();
    assert_eq!(sig.params[1].kind, ParamKind::Variadic);
    assert_eq!(sig.params[1].ty.as_ref().unwrap().text, "System.Int32[]");
    assert_eq!(sig.returns.as_ref().unwrap().nullable, Some(true));
    assert_eq!(
        get(&s, "Rich.Repo`1#Label").ty.as_ref().unwrap().nullable,
        Some(true)
    );
    let item = get(&s, "Rich.Repo`1#Item(System.Int32)");
    assert_eq!(item.kind, Kind::Property);
    assert_eq!(
        item.signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
            .origin,
        Origin::TypeParam
    );

    let limit = get(&s, "Rich.Repo`1#Limit");
    assert_eq!(limit.kind, Kind::Constant);
    assert_eq!(limit.value.as_deref(), Some("10"));
    assert_eq!(
        get(&s, "Rich.Repo`1#.ctor()").visibility,
        Visibility::Protected
    );
}

#[test]
fn html_nullable_context_and_extension_and_obsolete_come_from_the_declarations() {
    let body = format!(
        "<h3 id=\"methods\">Methods</h3>{}{}",
        member_block(
            "Lib.Ext.Shout(System.String)",
            "[NullableContext(1)]\npublic static string Shout(this string s)"
        ),
        member_block(
            "Lib.Ext.Old",
            "[Obsolete(&quot;use Save2&quot;, error: true)]\npublic void Old()"
        ),
    );
    let page = type_page("Class", "Ext", "Lib.Ext", "public static class Ext", &body);
    let s = html_snapshot(&[&page]);

    let shout = get(&s, "Lib.Ext#Shout(System.String)");
    assert_eq!(shout.ext.get("extension"), Some(&serde_json::json!(true)));
    assert_eq!(
        shout
            .signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
            .nullable,
        Some(false)
    );

    let old = get(&s, "Lib.Ext#Old()");
    let dep = old.deprecated.as_ref().unwrap();
    assert_eq!(dep.message.as_deref(), Some("use Save2"));
    assert!(dep.for_removal);
    assert!(old.signature.as_ref().unwrap().returns.is_none());
}
