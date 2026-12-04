//! Unit tests for `doc_path`, kept beside the private code they check.

use super::*;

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
fn a_member_title_drops_its_container_prefix() {
    let member = DocPath::canonical(vec!["Lib".into(), "Mode".into()], "Mode.fast".into());
    assert_eq!(member.dotted(), "Lib.Mode.fast");
    assert_eq!(member.name(), "fast");
}

#[test]
fn components_split_the_path_and_keep_the_name_whole() {
    assert_eq!(
        path(&["Lib", "Mode", "fast"]).components(),
        ["Lib", "Mode", "fast"]
    );
    assert_eq!(path(&["Lib", "...<"]).components(), ["Lib", "...<"]);
    assert_eq!(path(&["Lib"]).components(), ["Lib"]);
}

#[test]
fn the_key_joins_the_components_with_slashes() {
    assert_eq!(path(&["Lib", "Mode", "fast"]).key(), "Lib/Mode/fast");
}

#[test]
fn only_a_symbol_below_the_module_is_nested() {
    assert!(!path(&["Lib"]).is_nested());
    assert!(path(&["Lib", "Tag"]).is_nested());
}
