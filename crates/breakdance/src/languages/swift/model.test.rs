//! Unit tests for `model`, kept beside the private code they check.

use super::*;

#[test]
/// A member's title loses the container prefix it carries, and the name stays whole.
fn a_member_title_drops_its_container_prefix() {
    let ancestors = ["Lib".to_string(), "Mode".to_string()];
    assert_eq!(
        DocPage::canonical(&ancestors, "Mode.fast"),
        ["Lib", "Mode", "fast"]
    );
    assert_eq!(DocPage::canonical(&ancestors[..1], "...<"), ["Lib", "...<"]);
    assert_eq!(DocPage::canonical(&[], "Lib"), ["Lib"]);
}

#[test]
/// The title of a nested type names its containers once, so a member of it takes no container
/// twice.
fn a_nested_type_names_its_containers_once() {
    let outer = ["Lib".to_string(), "Renderer".to_string()];
    assert_eq!(
        DocPage::canonical(&outer, "Renderer.Style"),
        ["Lib", "Renderer", "Style"]
    );
    let inner = [
        "Lib".to_string(),
        "Renderer".to_string(),
        "Renderer.Style".to_string(),
    ];
    assert_eq!(
        DocPage::canonical(&inner, "quality"),
        ["Lib", "Renderer", "Style", "quality"]
    );
    let deep = [
        inner[0].clone(),
        inner[1].clone(),
        "Renderer.Style".into(),
        "Renderer.Style.Tone".into(),
    ];
    assert_eq!(
        DocPage::canonical(&deep, "Renderer.Style.Tone.warm"),
        ["Lib", "Renderer", "Style", "Tone", "warm"]
    );
}

#[test]
/// A URL key is the lowercase, percent-decoded path below `documentation/`.
fn a_url_key_is_the_decoded_lowercase_path_below_documentation() {
    let key = DocPage::url_key("https://x/documentation/Lib/Mode%28%29/?x=1#y");
    assert_eq!(key.as_deref(), Some("lib/mode()"));
    assert!(DocPage::url_key("https://x/elsewhere").is_none());
}

#[test]
/// A malformed escape is kept as written.
fn a_malformed_escape_is_kept_as_written() {
    let key = DocPage::url_key("/documentation/a%zz%2");
    assert_eq!(key.as_deref(), Some("a%zz%2"));
}
