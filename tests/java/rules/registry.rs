//! The Java rule registry: every breaking kind listed once, in the order the rules run.

use super_ast::languages::java::rules::rules;

#[test]
fn the_java_registry_has_every_breaking_kind_once_and_nothing_else() {
    let ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
    let breaking = include_str!("../../../src/ir/rules/breaking/java.txt");
    let kinds: Vec<&str> = breaking
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .collect();
    assert_eq!(ids, kinds);
}
