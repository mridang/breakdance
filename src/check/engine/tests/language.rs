//! Language-specific leak attribution: Go internal packages and PHP docs prose.

use super::*;

#[test]
fn go_internal_package_symbol_is_an_internal_leak() {
    let f = run(LANGS[6].1, "", false);
    let leaked: Vec<_> = f
        .iter()
        .filter(|f| f.rule == RULE_INTERNAL)
        .map(|f| f.symbol.as_str())
        .collect();
    assert!(
        leaked.contains(&"example.com/lib.Client.Store"),
        "{leaked:?}"
    );
    assert!(
        leaked.contains(&"example.com/lib.Client.Peek"),
        "{leaked:?}"
    );
}

#[test]
fn php_docs_prose_mentioning_a_tag_does_not_hide_the_symbol() {
    let f = run(LANGS[2].1, "", false);
    assert!(
        f.iter()
            .any(|f| f.symbol == "Demo\\Lib\\Client::peek()" && f.rule == RULE_INTERNAL)
    );
}
