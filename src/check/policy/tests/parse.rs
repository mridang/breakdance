//! Parsing of the policy file: keys, types, defaults and marker modes.

use crate::check::policy::Policy;

#[test]
fn parses_the_documented_example() {
    let p = Policy::parse(
        "[policy]\nallow_external = [\"Psr\\\\Http\\\\Message\\\\*\", \"java.*\", \
        \"dep::Headers\"]\n\
         public_api_markers = []\ninternal_markers = []\n",
    )
    .unwrap();
    assert!(!p.explicit());
    assert!(p.allows(None, "Psr\\Http\\Message\\ResponseInterface"));
    assert!(p.allows(Some("java.util.List"), "List<String>"));
    assert!(p.allows(None, "dep::Headers"));
    assert!(!p.allows(None, "dep::Other"));
}

#[test]
fn empty_policy_allows_nothing_and_is_default_mode() {
    let p = Policy::parse("").unwrap();
    assert!(!p.explicit());
    assert!(!p.allows(None, "dep.Headers"));
}

#[test]
fn markers_enable_explicit_mode() {
    let p = Policy::parse("[policy]\npublic_api_markers = [\"@api\"]").unwrap();
    assert!(p.explicit());
    assert_eq!(p.public_api_markers(), ["@api"]);
}

#[test]
fn unknown_keys_are_errors_with_the_key_named() {
    let top = Policy::parse("[polcy]\nallow_external = []")
        .unwrap_err()
        .to_string();
    assert!(top.contains("polcy"), "{top}");
    let inner = Policy::parse("[policy]\nallow_extern = []")
        .unwrap_err()
        .to_string();
    assert!(inner.contains("allow_extern"), "{inner}");
}

#[test]
fn wrong_types_and_bad_toml_are_errors() {
    assert!(Policy::parse("[policy]\nallow_external = \"dep.*\"").is_err());
    assert!(Policy::parse("[policy").is_err());
}

#[test]
fn language_defaults_extend_and_can_be_dropped() {
    let none = Policy::parse("").unwrap();
    assert_eq!(
        none.internal_rules("ruby").text_markers,
        ["@internal", "@api private"]
    );
    assert_eq!(none.internal_rules("rust").text_markers, ["doc(hidden)"]);
    assert_eq!(none.internal_rules("go").id_markers, ["/internal/"]);
    assert!(none.internal_rules("python").text_markers.is_empty());
    let extended = Policy::parse("[policy]\ninternal_markers = [\"@private\"]").unwrap();
    assert_eq!(
        extended.internal_rules("php").text_markers,
        ["@internal", "@private"]
    );
    let only =
        Policy::parse("[policy]\ndefault_internal_markers = false\ninternal_markers = [\"@x\"]")
            .unwrap();
    assert_eq!(only.internal_rules("php").text_markers, ["@x"]);
}
