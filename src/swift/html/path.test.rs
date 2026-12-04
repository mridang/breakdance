//! Unit tests for `path`, kept beside the private code they check.

use super::*;

fn entry(path: &str, name: &str) -> Entry<SwiftSig> {
    let sig = SwiftSig::default();
    let mut e = Entry::new("swift.func.op", path.to_string(), vec![], sig);
    e.name = name.to_string();
    e
}

#[test]
fn components_split_the_path_and_keep_the_name_whole() {
    let nested = entry("Lib.Mode.fast", "fast");
    assert_eq!(components(&nested), ["Lib", "Mode", "fast"]);
    assert_eq!(components(&entry("Lib...<", "...<")), ["Lib", "...<"]);
    assert_eq!(components(&entry("Lib", "Lib")), ["Lib"]);
}

#[test]
fn the_key_joins_the_components_with_slashes() {
    assert_eq!(key(&entry("Lib.Mode.fast", "fast")), "Lib/Mode/fast");
}
