//! Loads a snapshot into an in-memory SQLite database and runs the two leak checks.
//!
//! Reporting rule: a finding is attributed to the public-API symbol whose OWN signature (type,
//! parameters, return, throws, bounds, supertypes) starts the shortest path to the leaked type.
//! The walk does not pass through other public-API symbols (they report their own leaks), so
//! enclosing classes and packages that merely inherit the reach are not reported. It does pass
//! through hidden (non-public-API) symbols, so a dependency type exposed behind a leaked internal
//! type is still found. An internal leak is reported for the first hidden symbol on a path only.
//! `all_reaching` lifts both restrictions and gives the raw closure.

use super::policy::{InternalRules, Policy};
use super::report::{Finding, RULE_DEPENDENCY, RULE_INTERNAL};
use super::schema;
use crate::model::{Origin, Snapshot, Symbol, TypeRef};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::HashMap;

const PATH_SEPARATOR: char = '\u{1f}';

pub fn check(snapshot: &Snapshot, policy: &Policy, all_reaching: bool) -> Result<Vec<Finding>> {
    let conn = load(snapshot, policy)?;
    let rows = db::fetch(&conn, &schema::paths(all_reaching), |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, Option<String>>(4)?,
            r.get::<_, Option<String>>(5)?,
        ))
    })?;
    let mut findings = Vec::new();
    for (seed, node, rule, path, text, origin) in rows {
        let path: Vec<String> = path
            .split(PATH_SEPARATOR)
            .map(|p| p.strip_prefix("ext:").unwrap_or(p).to_string())
            .collect();
        let exposed = text.unwrap_or_else(|| node.clone());
        let finding = if rule == "dependency_leak" {
            let id = (!node.starts_with("ext:")).then_some(node.as_str());
            Finding {
                rule: RULE_DEPENDENCY.into(),
                symbol: seed,
                hint: Some(Policy::allow_hint(id, &exposed)),
                exposed,
                origin: origin.unwrap_or_else(|| "external".into()),
                path,
            }
        } else {
            Finding {
                rule: RULE_INTERNAL.into(),
                symbol: seed,
                exposed,
                origin: "internal".into(),
                path,
                hint: None,
            }
        };
        findings.push(finding);
    }
    Ok(findings)
}

fn load(snapshot: &Snapshot, policy: &Policy) -> Result<Connection> {
    let mut conn = Connection::open_in_memory()?;
    schema::create(&conn)?;
    let rules = policy.internal_rules(&snapshot.language);
    let marked = marked_flags(snapshot, policy);
    let tx = conn.transaction()?;
    schema::insert_config(&tx, policy.explicit())?;
    for (s, marked) in snapshot.symbols.iter().zip(&marked) {
        schema::insert_symbol(
            &tx,
            &s.id,
            enum_text(&s.kind)?,
            &s.name,
            enum_text(&s.visibility)?,
            is_internal(s, &rules),
            *marked,
            s.parent.as_deref(),
        )?;
    }
    let edges = Edges { tx: &tx, policy };
    for s in &snapshot.symbols {
        for t in mentioned(s) {
            let n = edges.type_node(t)?;
            schema::insert_edge(&tx, &s.id, &n, schema::KIND_MENTION)?;
        }
    }
    schema::derive(&tx)?;
    tx.commit()?;
    Ok(conn)
}

struct Edges<'a> {
    tx: &'a rusqlite::Transaction<'a>,
    policy: &'a Policy,
}

impl Edges<'_> {
    /// Records the node for a TypeRef and the edges to its generic arguments; returns its id.
    fn type_node(&self, t: &TypeRef) -> Result<String> {
        let id = match &t.target {
            Some(target) => target.clone(),
            None => format!("ext:{}", t.text),
        };
        let allowed =
            t.origin == Origin::External && self.policy.allows(t.target.as_deref(), &t.text);
        schema::insert_node(self.tx, &id, &t.text, enum_text(&t.origin)?, allowed)?;
        for arg in &t.args {
            let arg_id = self.type_node(arg)?;
            schema::insert_edge(self.tx, &id, &arg_id, schema::KIND_ARG)?;
        }
        Ok(id)
    }
}

/// Top-level types a symbol names directly, in snapshot order.
fn mentioned(s: &Symbol) -> Vec<&TypeRef> {
    let mut out: Vec<&TypeRef> = Vec::new();
    out.extend(s.ty.as_ref());
    if let Some(sig) = &s.signature {
        out.extend(sig.params.iter().filter_map(|p| p.ty.as_ref()));
        out.extend(sig.returns.as_ref());
        out.extend(sig.throws.iter());
    }
    out.extend(s.type_params.iter().flat_map(|tp| tp.bounds.iter()));
    out.extend(s.supertypes.iter().map(|st| &st.ty));
    out
}

fn enum_text<T: serde::Serialize>(v: &T) -> Result<String> {
    Ok(serde_json::to_value(v)?
        .as_str()
        .unwrap_or_default()
        .to_string())
}

fn is_internal(s: &Symbol, rules: &InternalRules) -> bool {
    s.internal
        || rules.id_markers.iter().any(|m| s.id.contains(m.as_str()))
        || has_marker(s, &rules.text_markers)
}

/// A marker counts when an annotation contains it or a docs line starts with it, so prose that
/// merely mentions a tag ("leaks an @internal type") does not hide the symbol.
fn has_marker(s: &Symbol, markers: &[String]) -> bool {
    markers.iter().any(|m| {
        s.annotations.iter().any(|a| a.contains(m.as_str()))
            || s.docs.as_deref().is_some_and(|d| {
                d.lines().any(|l| {
                    l.trim()
                        .trim_start_matches(['*', '/', '#', '!', ' '])
                        .starts_with(m.as_str())
                })
            })
    })
}

/// Per symbol (snapshot order): does it or an ancestor carry a public_api_marker?
fn marked_flags(snapshot: &Snapshot, policy: &Policy) -> Vec<bool> {
    let markers = policy.public_api_markers();
    let own: HashMap<&str, bool> = snapshot
        .symbols
        .iter()
        .map(|s| (s.id.as_str(), has_marker(s, markers)))
        .collect();
    let parent: HashMap<&str, &str> = snapshot
        .symbols
        .iter()
        .filter_map(|s| s.parent.as_deref().map(|p| (s.id.as_str(), p)))
        .collect();
    snapshot
        .symbols
        .iter()
        .map(|s| {
            let mut cur = Some(s.id.as_str());
            let mut hops = 0;
            while let Some(id) = cur {
                if own.get(id).copied().unwrap_or(false) {
                    return true;
                }
                hops += 1;
                cur = parent.get(id).copied().filter(|_| hops < 64);
            }
            false
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANGS: [(&str, &str); 10] = [
        (
            "java",
            include_str!("../../languages/java/fixtures/snapshots/leakdemo-java.json"),
        ),
        (
            "dotnet",
            include_str!("../../languages/dotnet/fixtures/snapshots/leakdemo-dotnet.json"),
        ),
        (
            "php",
            include_str!("../../languages/php/fixtures/snapshots/leakdemo-php.json"),
        ),
        (
            "python",
            include_str!("../../languages/python/fixtures/snapshots/leakdemo-python.json"),
        ),
        (
            "ruby",
            include_str!("../../languages/ruby/fixtures/snapshots/leakdemo-ruby.json"),
        ),
        (
            "typescript",
            include_str!("../../languages/typescript/fixtures/snapshots/leakdemo-typescript.json"),
        ),
        (
            "go",
            include_str!("../../languages/go/fixtures/snapshots/leakdemo-go.json"),
        ),
        (
            "rust",
            include_str!("../../languages/rust/fixtures/snapshots/leakdemo-rust.json"),
        ),
        (
            "swift",
            include_str!("../../languages/swift/fixtures/snapshots/leakdemo-swift.json"),
        ),
        (
            "dart",
            include_str!("../../languages/dart/fixtures/snapshots/leakdemo-dart.json"),
        ),
    ];

    fn snap(json: &str) -> Snapshot {
        serde_json::from_str(json).unwrap()
    }

    fn run(json: &str, policy: &str, all: bool) -> Vec<Finding> {
        check(&snap(json), &Policy::parse(policy).unwrap(), all).unwrap()
    }

    #[test]
    fn every_leakdemo_reports_the_internal_and_the_dependency_leak() {
        for (lang, json) in LANGS {
            let f = run(json, "", false);
            let internal: Vec<_> = f.iter().filter(|f| f.rule == RULE_INTERNAL).collect();
            let dep: Vec<_> = f.iter().filter(|f| f.rule == RULE_DEPENDENCY).collect();
            assert!(!internal.is_empty(), "{lang}: no internal leak in {f:#?}");
            assert!(!dep.is_empty(), "{lang}: no dependency leak in {f:#?}");
            assert!(
                dep.iter()
                    .all(|d| d.exposed.to_lowercase().contains("headers")),
                "{lang}: unexpected dependency leak {dep:#?}"
            );
            assert!(
                f.iter().all(|f| f.path.len() >= 2 && f.path[0] == f.symbol),
                "{lang}: {f:#?}"
            );
        }
    }

    #[test]
    fn allow_external_suppresses_only_the_dependency_leak() {
        for (lang, json) in LANGS {
            let all = run(json, "", false);
            let allowed = run(json, "[policy]\nallow_external = [\"*Headers\"]", false);
            assert!(
                allowed.iter().all(|f| f.rule == RULE_INTERNAL),
                "{lang}: {allowed:#?}"
            );
            let internal = all.iter().filter(|f| f.rule == RULE_INTERNAL).count();
            assert_eq!(allowed.len(), internal, "{lang}");
        }
    }

    #[test]
    fn java_findings_are_attributed_to_the_member_not_the_class() {
        let f = run(LANGS[0].1, "", false);
        let symbols: Vec<_> = f
            .iter()
            .map(|f| (f.rule.as_str(), f.symbol.as_str()))
            .collect();
        assert_eq!(
            symbols,
            [
                (RULE_DEPENDENCY, "demo.lib.Client#headers()"),
                (RULE_INTERNAL, "demo.lib.Client#peek()"),
            ]
        );
        assert_eq!(f[1].path, ["demo.lib.Client#peek()", "demo.lib.Internals"]);
    }

    #[test]
    fn all_reaching_adds_the_enclosing_symbols() {
        let narrow = run(LANGS[0].1, "", false);
        let raw = run(LANGS[0].1, "", true);
        assert!(raw.len() > narrow.len());
        assert!(
            raw.iter()
                .any(|f| f.symbol == "demo.lib.Client" && f.rule == RULE_INTERNAL)
        );
        let client = raw
            .iter()
            .find(|f| f.symbol == "demo.lib.Client" && f.rule == RULE_INTERNAL)
            .unwrap();
        assert_eq!(
            client.path,
            [
                "demo.lib.Client",
                "demo.lib.Client#peek()",
                "demo.lib.Internals"
            ]
        );
    }

    #[test]
    fn dependency_hint_names_the_glob_to_add() {
        let f = run(LANGS[0].1, "", false);
        assert_eq!(f[0].hint.as_deref(), Some("allow_external = [\"dep.*\"]"));
        assert!(f[1].hint.is_none());
    }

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

    const EXPLICIT: &str = r#"{
      "schema_version": 1, "language": "php", "package": "p",
      "source": {"tool": "t", "tool_version": null, "format_version": null},
      "unresolved": [],
      "symbols": [
        {"id": "A", "kind": "class", "name": "A", "parent": null, "visibility": "public", "modifiers": [],
         "type_params": [], "supertypes": [], "signature": null, "ty": null, "value": null, "deprecated": null,
         "internal": false, "docs": "A client.\n@api", "annotations": [], "ext": {}},
        {"id": "A::get()", "kind": "method", "name": "get", "parent": "A", "visibility": "public", "modifiers": [],
         "type_params": [], "supertypes": [], "ty": null, "value": null, "deprecated": null,
         "signature": {"params": [], "returns": {"text": "B", "origin": "internal", "target": "B", "args": [], "nullable": null}, "throws": []},
         "internal": false, "docs": null, "annotations": [], "ext": {}},
        {"id": "B", "kind": "class", "name": "B", "parent": null, "visibility": "public", "modifiers": [],
         "type_params": [], "supertypes": [], "signature": null, "ty": null, "value": null, "deprecated": null,
         "internal": false, "docs": null, "annotations": [], "ext": {}}
      ]
    }"#;

    #[test]
    fn default_mode_treats_public_unmarked_classes_as_public_api() {
        assert!(run(EXPLICIT, "", false).is_empty());
    }

    #[test]
    fn explicit_mode_reports_a_public_but_unmarked_class_as_internal_api() {
        let f = run(EXPLICIT, "[policy]\npublic_api_markers = [\"@api\"]", false);
        assert_eq!(f.len(), 1, "{f:#?}");
        assert_eq!(f[0].rule, RULE_INTERNAL);
        assert_eq!(f[0].symbol, "A::get()");
        assert_eq!(f[0].path, ["A::get()", "B"]);
    }

    #[test]
    fn marking_the_class_too_makes_explicit_mode_clean() {
        let json = EXPLICIT.replace(
            "\"internal\": false, \"docs\": null, \"annotations\": [], \"ext\": {}}\n      ]",
            "\"internal\": false, \"docs\": \"@api\", \"annotations\": [], \"ext\": {}}\n      ]",
        );
        assert!(run(&json, "[policy]\npublic_api_markers = [\"@api\"]", false).is_empty());
    }

    #[test]
    fn internal_markers_from_the_policy_hide_a_symbol() {
        let json = EXPLICIT.replace(
            "\"docs\": null, \"annotations\": [], \"ext\": {}}\n      ]",
            "\"docs\": \"@private\", \"annotations\": [], \"ext\": {}}\n      ]",
        );
        let f = run(&json, "[policy]\ninternal_markers = [\"@private\"]", false);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].exposed, "B");
    }
}
