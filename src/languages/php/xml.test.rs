use super::*;

/// The error a document gives, as the command line prints it.
fn error(input: &str) -> String {
    format!("{:#}", Xml::parse(input).err().unwrap())
}

#[test]
fn the_root_must_be_a_project() {
    assert!(error("<root/>").contains("root element is <root>"));
    assert!(error("").contains("input has no root element"));
}

#[test]
fn an_unclosed_element_is_named() {
    assert_eq!(
        error("<project><file><class>"),
        "phpdoc: XML ends inside <class>"
    );
}

#[test]
fn references_stand_for_their_text_and_unknown_ones_stay() {
    let root = Xml::parse("<project><n>&#65;&amp;&lt;&x;</n></project>").unwrap();
    assert_eq!(root.child_text("n"), "A&<&x;");
}

#[test]
fn a_docblock_joins_its_long_description_and_builds_tag_bodies() {
    let root = Xml::parse(
        r#"<project><docblock><description>Short.</description>
<long-description>Long.</long-description>
<tag name="param" type="int" variable="$n" description=""/></docblock></project>"#,
    )
    .unwrap();
    let doc = root.doc();
    assert_eq!(doc.params(), vec![("n", "int")]);
    let symbol = doc.apply(
        false,
        crate::model::Symbol::new("x", crate::model::Kind::Class, "x"),
    );
    assert_eq!(symbol.docs.as_deref(), Some("Short.\n\nLong."));
}

#[test]
fn a_declaration_without_a_full_name_joins_its_namespace_and_name() {
    let root = Xml::parse(
        r#"<project><file path="a.php"><class namespace="\N" line="x"><name>C</name></class>
</file></project>"#,
    )
    .unwrap();
    let class = Declaration::all(&root)[0];
    assert_eq!(class.full_name(), "N\\C");
    assert_eq!(class.short(), "C");
    assert_eq!(class.location(class.node).and_then(|l| l.line), Some(0));
}
