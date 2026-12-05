use super::*;

/// A tag with the given body.
fn tag(body: &str) -> Tag {
    Tag {
        name: "param".into(),
        body: body.into(),
    }
}

#[test]
fn type_ends_at_the_first_whitespace_outside_brackets() {
    assert_eq!(
        tag("array<int, string> $items the list").split(),
        ("array<int, string>", "$items the list")
    );
    assert_eq!(tag("int|null  $x").split(), ("int|null", "$x"));
}

#[test]
fn a_type_without_a_remainder_has_an_empty_remainder() {
    assert_eq!(tag("string").split(), ("string", ""));
}

#[test]
fn quotes_are_not_literals_in_a_tag_body() {
    assert_eq!(tag("'a b' x").split(), ("'a", "b' x"));
}

#[test]
fn a_summary_line_is_a_description_or_one_tag() {
    let plain = Doc::summary(Some("* Builds it."));
    assert_eq!(plain.description, "Builds it.");
    assert!(plain.tags.is_empty());
    let tagged = Doc::summary(Some("@param int $n how many"));
    assert_eq!(tagged.params(), vec![("n", "int")]);
}

#[test]
fn a_deprecated_tag_gives_its_version_and_message() {
    let doc = Doc::summary(Some("@deprecated 4.0 use other()"));
    let symbol = doc.apply(false, Symbol::new("x", crate::model::Kind::Method, "x"));
    let deprecated = symbol.deprecated.unwrap();
    assert_eq!(deprecated.since.as_deref(), Some("4.0"));
    assert_eq!(deprecated.message.as_deref(), Some("use other()"));
}

#[test]
fn the_page_flag_deprecates_without_a_tag() {
    let symbol = Doc::default().apply(true, Symbol::new("x", crate::model::Kind::Method, "x"));
    assert!(
        symbol
            .deprecated
            .is_some_and(|d| d.since.is_none() && d.message.is_none())
    );
}

#[test]
fn template_tags_give_type_parameters_with_their_bounds() {
    let types = Types::new(&["N\\Base".into()]);
    let doc = Doc::summary(Some("@template-covariant T of Base"));
    let params = doc.type_params(&types, "N");
    assert_eq!(params[0].name, "T");
    assert_eq!(params[0].variance.as_deref(), Some("covariant"));
    assert_eq!(params[0].bounds[0].target.as_deref(), Some("n\\base"));
}

#[test]
fn thrown_types_are_listed_once() {
    let doc = Doc::new(
        String::new(),
        ["\\E a", "\\E b"]
            .map(|b| ("throws".into(), b.into()))
            .into_iter(),
    );
    let thrown = doc.throws(&Types::new(&[]), "", &Scope::default());
    assert_eq!(thrown.len(), 1);
    assert_eq!(thrown[0].nullable, Some(false));
}
