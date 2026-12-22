//! Unit tests for `convert`, kept beside the code they check.

use super::*;

fn snapshot(pages: &[(&str, &str, &str)]) -> Snapshot {
    snapshot_with(pages, &[])
}

fn snapshot_with(pages: &[(&str, &str, &str)], references: &[Reference]) -> Snapshot {
    let read: Vec<TsPage> = pages
        .iter()
        .filter_map(|(name, title, body)| {
            TsPage::read(&format!(
                r#"<html><body><div class="col-content"><div class="tsd-page-title"><ul
class="tsd-breadcrumb"><li><a>{name}</a></li></ul><h1>{title}</h1></div>{body}</div></body>
</html>"#
            ))
        })
        .collect();
    Conversion::new(&read, references).snapshot()
}

fn ids(s: &Snapshot) -> Vec<&str> {
    s.symbols.iter().map(|s| s.id.as_str()).collect()
}

#[test]
fn repeated_member_ids_are_suffixed_in_page_order_but_pages_keep_theirs() {
    let body = r#"<ul class="tsd-signatures"><li><div class="tsd-signature">f(): void</div></li>
<li><div class="tsd-signature">f(): void</div></li><li><div
class="tsd-signature">f(): void</div></li></ul>"#;
    let s = snapshot(&[
        ("f", "Function f", body),
        ("C", "Class C", ""),
        ("C", "Class C", ""),
    ]);
    assert_eq!(ids(&s), vec!["C", "C", "f()", "f()~2", "f()~3"]);
}

#[test]
fn a_getter_without_a_setter_is_a_readonly_property() {
    let body = r#"<section class="tsd-member"><h3><span>id</span></h3><ul
class="tsd-signatures"><li><div class="tsd-signature">get id(): string</div></li></ul></section>"#;
    let s = snapshot(&[("Box", "Class Box", body)]);
    let id = &s.symbols[1];
    assert_eq!((id.id.as_str(), id.kind), ("Box#id", Kind::Property));
    assert_eq!(id.modifiers, vec!["readonly"]);
    assert_eq!(id.ext["accessor"], "get");
}

#[test]
fn a_member_type_naming_a_class_type_parameter_is_marked() {
    let body = r#"<section class="tsd-member"><h3><span>put</span></h3><ul
class="tsd-signatures"><li><div class="tsd-signature">put&lt;U&gt;(t: T, u: U): V</div></li>
</ul></section>"#;
    let s = snapshot(&[("Box", "Class Box&lt;T&gt;", body)]);
    let sig = s.symbols[1].signature.as_ref().unwrap();
    let origins: Vec<Origin> = sig
        .params
        .iter()
        .map(|p| p.ty.as_ref().unwrap().origin)
        .collect();
    assert_eq!(origins, vec![Origin::TypeParam, Origin::TypeParam]);
    assert_eq!(sig.returns.as_ref().unwrap().origin, Origin::Unknown);
}

#[test]
fn members_without_a_name_and_keyless_index_signatures_are_noted() {
    let body = r#"<section class="tsd-member"><h3><span></span></h3></section>
<ul class="tsd-signatures"><li class="tsd-index-signature"><div
class="tsd-signature">[broken: string</div></li></ul>"#;
    let s = snapshot(&[("Box", "Class Box", body), ("x", "Variable x", "")]);
    let reasons: Vec<&str> = s.unresolved.iter().map(|n| n.reason.as_str()).collect();
    assert_eq!(
        reasons,
        vec![
            "index signature without a key",
            "member without a name",
            "page has no declaration signature"
        ]
    );
}

#[test]
fn an_inherited_label_on_a_known_page_is_qualified() {
    let body = r#"<section class="tsd-member"><h3><span>n</span></h3><div
class="tsd-signature">n: number</div><aside class="tsd-sources"><p>Inherited from
Base.n</p></aside></section>"#;
    let s = snapshot(&[("Base", "Class Base", ""), ("Sub", "Class Sub", body)]);
    let n = s.symbols.iter().find(|s| s.id == "Sub#n").unwrap();
    assert_eq!(n.ext["inherited_from"], "Base#n");
}

#[test]
fn a_variable_typed_by_an_object_literal_becomes_its_members() {
    let body =
        r#"<div class="tsd-signature">default: { publish(a: X): void; retries?: number; }</div>"#;
    let s = snapshot(&[("default", "Variable default", body)]);
    let [owner, publish, retries] = &s.symbols[..] else {
        panic!("expected the variable and its two members");
    };
    assert_eq!(owner.ty, None);
    assert_eq!(owner.ext["object_literal"], true);
    assert_eq!(
        (publish.id.as_str(), publish.kind, publish.parent.as_deref()),
        ("default.publish", Kind::Method, Some("default"))
    );
    let sig = publish.signature.as_ref().unwrap();
    assert_eq!(sig.returns.as_ref().unwrap().text, "void");
    assert_eq!(sig.params[0].name, "a");
    assert_eq!(
        (retries.id.as_str(), retries.kind),
        ("default.retries", Kind::Property)
    );
    assert_eq!(retries.modifiers, vec!["optional"]);
    assert_eq!(retries.ty.as_ref().unwrap().text, "number");
}

#[test]
fn a_symbol_records_the_definition_of_each_alias_its_types_name() {
    let alias = r#"<div class="tsd-signature">ReleaseType: "major" | "minor"</div>"#;
    let run = concat!(
        r#"<ul class="tsd-signatures"><li><div class="tsd-signature">"#,
        "run(): Promise&lt;ReleaseType | null&gt;</div></li></ul>"
    );
    let s = snapshot(&[
        ("ReleaseType", "Type Alias ReleaseType", alias),
        ("run", "Function run", run),
    ]);
    let run = s.symbols.iter().find(|s| s.id == "run()").unwrap();
    assert_eq!(run.ext["type_alias.ReleaseType"], r#""major" | "minor""#);
}

#[test]
fn a_symbol_records_the_defaults_of_each_generic_alias_its_types_name() {
    let alias = r#"<div class="tsd-signature">Matcher&lt;T = string&gt;: string | RegExp</div>"#;
    let run = concat!(
        r#"<ul class="tsd-signatures"><li><div class="tsd-signature">"#,
        "run(): readonly Matcher[]</div></li></ul>"
    );
    let s = snapshot(&[
        ("Matcher", "Type Alias Matcher", alias),
        ("run", "Function run", run),
    ]);
    let run = s.symbols.iter().find(|s| s.id == "run()").unwrap();
    assert_eq!(
        run.ext["type_alias_defaults.Matcher"],
        serde_json::json!(["string"])
    );
}

#[test]
fn a_reference_is_a_symbol_under_its_exported_name_with_its_targets_kind() {
    let reference = Reference {
        name: "default".into(),
        target: "Plugin".into(),
    };
    let s = snapshot_with(&[("Plugin", "Class Plugin", "")], &[reference]);
    let exported = s.symbols.iter().find(|s| s.id == "default").unwrap();
    assert_eq!(
        (exported.kind, exported.name.as_str()),
        (Kind::Class, "default")
    );
    assert!(ids(&s).contains(&"Plugin"));
}

#[test]
fn a_reference_to_a_declaration_the_pages_lack_gives_no_symbol() {
    let reference = Reference {
        name: "Gone".into(),
        target: "Elsewhere".into(),
    };
    let s = snapshot_with(&[("Plugin", "Class Plugin", "")], &[reference]);
    assert!(!ids(&s).contains(&"Gone"));
}

#[test]
fn a_reference_carries_its_targets_members_under_the_exported_name() {
    let reference = Reference {
        name: "default".into(),
        target: "Plugin".into(),
    };
    let body = r#"<section class="tsd-member"><h3><span>run</span></h3>
<div class="tsd-signature"><span>run</span>(): void</div></section>"#;
    let s = snapshot_with(&[("Plugin", "Class Plugin", body)], &[reference]);
    let member = s
        .symbols
        .iter()
        .find(|s| s.name == "run" && s.parent.as_deref() == Some("default"));
    assert!(member.is_some());
    assert!(
        s.symbols
            .iter()
            .any(|s| s.name == "run" && s.parent.as_deref() == Some("Plugin"))
    );
}

#[test]
fn a_reference_writes_its_members_types_under_the_exported_name() {
    let reference = Reference {
        name: "default".into(),
        target: "Plugin".into(),
    };
    let body = r#"<section class="tsd-member"><h3><span>make</span></h3>
<div class="tsd-signature"><span>make</span>(): Plugin</div></section>"#;
    let s = snapshot_with(&[("Plugin", "Class Plugin", body)], &[reference]);
    let make = s
        .symbols
        .iter()
        .find(|s| s.name == "make" && s.parent.as_deref() == Some("default"));
    let returns = make
        .and_then(|m| m.signature.as_ref())
        .and_then(|sig| sig.returns.as_ref());
    assert_eq!(returns.map(|t| t.text.as_str()), Some("default"));
}

#[test]
fn a_constructor_carries_no_type_parameters_of_its_own() {
    let body = r#"<section class="tsd-member"><h3><span>constructor</span></h3><ul
class="tsd-signatures"><li><div class="tsd-signature">new Box&lt;T = string&gt;(): Box&lt;T&gt;</div></li>
</ul></section>"#;
    let s = snapshot(&[("Box", "Class Box&lt;T = string&gt;", body)]);
    let ctor = s
        .symbols
        .iter()
        .find(|x| x.kind == Kind::Constructor)
        .unwrap();
    assert!(ctor.type_params.is_empty());
    assert_eq!(s.symbols[0].type_params.len(), 1);
}
