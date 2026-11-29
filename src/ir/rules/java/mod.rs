//! The Java breakage rules: japicmp's compatibility checks (JLS 13.4) over the IR, one typed rule
//! per kind in `languages/java/rules/breaking.txt`. Each rule compares a public symbol of the old
//! snapshot with the new one; `facts` holds the derived relations they read. The shared
//! `OBJECT_REMOVED` rule is not registered for Java: it compares qualified names only, so it
//! reports a method that a subclass still inherits from its superclass as removed, which japicmp
//! does not. Java's member removals are the rules below, which do follow inheritance.

/// Declares a unit struct for one rule. `$check` takes the old and the new side and returns the
/// qualified names of the symbols the rule reports, in order. Paths are absolute because the
/// macro expands in the child modules.
macro_rules! breakage {
    ($name:ident, $id:literal, $message:literal, $check:path) => {
        breakage!($name, $id, $message, $check, Breaking);
    };
    ($name:ident, $id:literal, $message:literal, $check:path, $severity:ident) => {
        pub struct $name;

        impl $crate::ir::rule::Rule for $name {
            fn id(&self) -> &'static str {
                $id
            }

            fn severity(&self) -> $crate::ir::rule::Severity {
                $crate::ir::rule::Severity::$severity
            }

            fn message(&self) -> &'static str {
                $message
            }

            fn check(
                &self,
                conn: &rusqlite::Connection,
                pair: $crate::ir::rule::SnapshotPair,
            ) -> anyhow::Result<Vec<$crate::ir::rule::Finding>> {
                let (old, new) = $crate::ir::rules::java::facts::Side::pair(conn, pair)?;
                Ok($crate::ir::rules::java::report(
                    self,
                    &old,
                    $check(&old, &new),
                ))
            }
        }
    };
}

pub mod facts;
pub mod members;
pub mod types;

use crate::ir::rule::{Finding, Rule, render};
use facts::{Side, Sym};
use std::collections::HashSet;

/// Every rule of the language, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(types::ClassTypeChanged),
        Box::new(types::ClassNowAbstract),
        Box::new(types::ClassNowFinal),
        Box::new(types::ClassLessAccessible),
        Box::new(members::MemberLessAccessible),
        Box::new(members::MethodNowFinal),
        Box::new(members::MethodRemoved),
        Box::new(members::MethodRemovedInSuperclass),
        Box::new(members::FieldRemoved),
        Box::new(members::FieldRemovedInSuperclass),
        Box::new(members::ConstructorRemoved),
        Box::new(members::EnumConstantRemoved),
        Box::new(members::NestedTypeRemoved),
        Box::new(types::SupertypeRemoved),
        Box::new(members::MethodNowStatic),
        Box::new(members::MethodNowInstance),
        Box::new(members::FieldNowStatic),
        Box::new(members::FieldNowInstance),
        Box::new(members::FieldNowFinal),
        Box::new(members::ConstantValueChanged),
        Box::new(members::FieldTypeChanged),
        Box::new(members::ReturnTypeChanged),
        Box::new(members::MethodAddedToInterface),
        Box::new(members::AbstractMethodAddedToClass),
    ]
}

/// Turns the symbols a rule reports into findings. A symbol reported twice is reported once. The
/// kind and the location come from the old side, where every reported symbol lives.
fn report(rule: &dyn Rule, old: &Side, hits: Vec<String>) -> Vec<Finding> {
    let mut seen = HashSet::new();
    hits.into_iter()
        .filter(|symbol| seen.insert(symbol.clone()))
        .map(|symbol| {
            let sym: Option<&Sym> = old.get(&symbol);
            let kind = sym
                .map(|s| match s.kind {
                    Some(kind) => kind.as_str().to_string(),
                    None => s.source_kind.clone(),
                })
                .unwrap_or_default();
            Finding {
                rule: rule.id(),
                severity: rule.severity(),
                message: render(rule.message(), &[("kind", &kind), ("symbol", &symbol)]),
                file: sym.and_then(|s| s.file.clone()),
                line: sym.and_then(|s| s.line),
                symbol,
            }
        })
        .collect()
}

#[cfg(test)]
pub mod testing {
    //! Builds snapshots the way the Java adapter writes them, so the rules are tested on the same
    //! shape of input as a real run.

    use crate::ir::load::load;
    use crate::ir::rule::{Finding, Rule, SnapshotPair};
    use crate::model::Snapshot;
    use rusqlite::Connection;
    use serde_json::{Value, json};

    /// One symbol. `parent` is the container's id, `mods` the modifier words.
    pub fn sym(id: &str, kind: &str, vis: &str, parent: Option<&str>, mods: &[&str]) -> Value {
        let name = id
            .rsplit(['#', '.', '$'])
            .next()
            .unwrap_or(id)
            .split('(')
            .next()
            .unwrap_or(id)
            .to_string();
        json!({
            "id": id,
            "kind": kind,
            "name": name,
            "parent": parent,
            "visibility": vis,
            "modifiers": mods,
            "type_params": [],
            "supertypes": [],
            "signature": null,
            "ty": null,
            "value": null,
            "deprecated": null,
            "internal": false,
            "docs": null,
            "annotations": [],
            "location": null,
            "ext": {},
        })
    }

    /// The same symbol with supertypes, each written as `extends` (or `implements`) of `targets`.
    pub fn with_supers(mut symbol: Value, relation: &str, targets: &[&str]) -> Value {
        let supers: Vec<Value> = targets
            .iter()
            .map(|t| {
                json!({
                    "relation": relation,
                    "ty": {"text": t, "origin": "internal", "target": t, "args": [], "nullable": null}
                })
            })
            .collect();
        symbol["supertypes"] = Value::Array(supers);
        symbol
    }

    pub fn snapshot(symbols: Vec<Value>) -> Snapshot {
        serde_json::from_value(json!({
            "schema_version": 1,
            "language": "java",
            "package": "p",
            "source": {"tool": "test", "tool_version": null, "format_version": null},
            "symbols": symbols,
            "unresolved": [],
        }))
        .expect("test snapshot")
    }

    /// Loads both sides into one scratch database and runs the rule on them.
    pub fn run(rule: &dyn Rule, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
        let mut conn = Connection::open_in_memory().unwrap();
        let old_id = load(&mut conn, old).unwrap();
        let new_id = load(&mut conn, new).unwrap();
        rule.check(
            &conn,
            SnapshotPair {
                old: old_id,
                new: new_id,
            },
        )
        .unwrap()
    }

    /// The symbols a run reported, in order.
    pub fn reported(findings: &[Finding]) -> Vec<&str> {
        findings.iter().map(|f| f.symbol.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_java_registry_has_every_breaking_kind_once_and_nothing_else() {
        let ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
        let breaking = include_str!("../../../../languages/java/rules/breaking.txt");
        let kinds: Vec<&str> = breaking
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .collect();
        assert_eq!(ids, kinds);
    }
}
