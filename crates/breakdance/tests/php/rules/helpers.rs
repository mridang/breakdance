//! Shared fixtures for the PHP rule tests: the snapshots, symbols and the rule runner.

use super::*;

/// Each finding of one rule over two snapshots. Every finding fills the fields its code needs and
/// carries a code the rule declares.
pub(crate) fn run(rule: &str, old: Vec<Symbol>, new: Vec<Symbol>) -> Vec<Finding> {
    let mut conn = Connection::open_in_memory().unwrap();
    let old_id = load(&mut conn, &snapshot(old)).unwrap();
    let new_id = load(&mut conn, &snapshot(new)).unwrap();
    let rules = rules();
    let found = rules.iter().find(|r| r.id() == rule).unwrap();
    let findings = found
        .check(
            &conn,
            SnapshotPair {
                old: old_id,
                new: new_id,
            },
        )
        .unwrap();
    for finding in &findings {
        assert!(
            finding.facts.missing().is_empty(),
            "{rule}: missing {:?}",
            finding.facts.missing()
        );
        assert!(found.codes().contains(&finding.facts.code), "{rule}");
    }
    findings
}

/// A snapshot of the given symbols, for the PHP language.
pub(crate) fn snapshot(symbols: Vec<Symbol>) -> Snapshot {
    Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "php".into(),
        package: "demo".into(),
        source: SourceInfo {
            tool: "test".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved: vec![],
    }
}

/// A symbol with the given id, kind and visibility.
pub(crate) fn sym(id: &str, kind: Kind, vis: Vis) -> Symbol {
    let mut s = Symbol::new(id, kind, id);
    s.visibility = vis;
    s
}

/// A public class with the given id.
pub(crate) fn class(id: &str) -> Symbol {
    sym(id, Kind::Class, Vis::Public)
}

/// A public abstract class with the given id.
pub(crate) fn abstract_class(id: &str) -> Symbol {
    let mut s = class(id);
    s.modifiers.push("abstract".into());
    s
}

/// The symbol with an `extends` supertype naming the given parent.
pub(crate) fn extending(mut s: Symbol, parent: &str) -> Symbol {
    s.supertypes.push(Supertype {
        relation: "extends".into(),
        ty: TypeRef::text(parent),
    });
    s
}

/// A member of the given owner with the given name, kind and visibility.
pub(crate) fn member(owner: &str, name: &str, kind: Kind, vis: Vis) -> Symbol {
    let mut s = sym(&format!("{owner}::{name}"), kind, vis);
    s.parent = Some(owner.to_string());
    s
}

/// The symbol with the given native type text.
pub(crate) fn typed(mut s: Symbol, text: &str) -> Symbol {
    s.ty = Some(TypeRef::text(text));
    s
}

/// The symbol with the given value text.
pub(crate) fn valued(mut s: Symbol, value: &str) -> Symbol {
    s.value = Some(value.to_string());
    s
}

/// The symbol with the given modifier words added.
pub(crate) fn modified(mut s: Symbol, words: &[&str]) -> Symbol {
    s.modifiers.extend(words.iter().map(|w| w.to_string()));
    s
}
