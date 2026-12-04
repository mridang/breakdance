//! Unit tests for `model`, kept beside the private code they check.

use super::*;

/// A canonical path built from its parts, the last one being the title.
fn path(parts: &[&str]) -> DocPath {
    DocPath::canonical(
        parts[..parts.len() - 1]
            .iter()
            .map(|p| p.to_string())
            .collect(),
        parts[parts.len() - 1].to_string(),
    )
}

#[test]
/// A member's title loses the container prefix it carries.
fn a_member_title_drops_its_container_prefix() {
    let member = DocPath::canonical(vec!["Lib".into(), "Mode".into()], "Mode.fast".into());
    assert_eq!(member.dotted(), "Lib.Mode.fast");
    assert_eq!(member.name(), "fast");
}

#[test]
/// Components split the path, but the name stays whole.
fn components_split_the_path_and_keep_the_name_whole() {
    assert_eq!(
        path(&["Lib", "Mode", "fast"]).components(),
        ["Lib", "Mode", "fast"]
    );
    assert_eq!(path(&["Lib", "...<"]).components(), ["Lib", "...<"]);
    assert_eq!(path(&["Lib"]).components(), ["Lib"]);
}

#[test]
/// The key joins the components with slashes.
fn the_key_joins_the_components_with_slashes() {
    assert_eq!(path(&["Lib", "Mode", "fast"]).key(), "Lib/Mode/fast");
}

#[test]
/// Only a symbol below the module is nested.
fn only_a_symbol_below_the_module_is_nested() {
    assert!(!path(&["Lib"]).is_nested());
    assert!(path(&["Lib", "Tag"]).is_nested());
}

#[test]
/// A URL key is the lowercase, percent-decoded path below `documentation/`.
fn a_url_key_is_the_decoded_lowercase_path_below_documentation() {
    let key = UrlKey::parse("https://x/documentation/Lib/Mode%28%29/?x=1#y");
    assert_eq!(key.as_ref().map(UrlKey::as_str), Some("lib/mode()"));
    assert!(UrlKey::parse("https://x/elsewhere").is_none());
}

#[test]
/// A malformed escape is kept as written.
fn a_malformed_escape_is_kept_as_written() {
    let key = UrlKey::parse("/documentation/a%zz%2");
    assert_eq!(key.as_ref().map(UrlKey::as_str), Some("a%zz%2"));
}
