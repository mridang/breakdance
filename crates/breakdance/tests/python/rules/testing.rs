//! Builders for the snapshots the Python rule tests compare, and the run that checks one rule over
//! them.

/// Builders for the snapshots the rule tests compare.
use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, Rule, SnapshotPair};
use breakdance::model::{
    Kind, Param, ParamKind, Signature, Snapshot, SourceInfo, Symbol, TypeRef, Visibility,
};
use rusqlite::Connection;

/// A snapshot holding the package `pkg` and the given symbols.
pub fn package(members: Vec<Symbol>) -> Snapshot {
    let mut symbols = vec![public(Symbol::new("pkg", Kind::Package, "pkg"), None)];
    symbols.extend(members);
    Snapshot {
        schema_version: 1,
        language: "python".into(),
        package: "pkg".into(),
        source: SourceInfo {
            tool: "griffe".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved: vec![],
    }
}

pub(super) fn public(mut s: Symbol, parent: Option<&str>) -> Symbol {
    s.visibility = Visibility::Public;
    s.parent = parent.map(String::from);
    s
}

/// A public member of `parent`, named by the last segment of its id.
pub fn member(id: &str, kind: Kind, parent: &str) -> Symbol {
    let name = id.rsplit('.').next().unwrap_or(id);
    public(Symbol::new(id, kind, name), Some(parent))
}

pub fn class(id: &str, parent: &str) -> Symbol {
    member(id, Kind::Class, parent)
}

/// A callable with the given parameters and return type text.
pub fn function(
    id: &str,
    kind: Kind,
    parent: &str,
    params: Vec<Param>,
    returns: Option<&str>,
) -> Symbol {
    let mut s = member(id, kind, parent);
    s.signature = Some(Signature {
        params,
        returns: returns.map(TypeRef::text),
        throws: vec![],
    });
    s
}

pub fn param(name: &str, kind: ParamKind, optional: bool, default: Option<&str>) -> Param {
    Param {
        name: name.into(),
        kind,
        ty: None,
        optional,
        default: default.map(String::from),
    }
}

/// Loads both snapshots into one database and runs the rule over them.
pub fn run(rule: &impl Rule, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
    let mut conn = Connection::open_in_memory().unwrap();
    let old_id = load(&mut conn, old).unwrap();
    let new_id = load(&mut conn, new).unwrap();
    let findings = rule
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
            "{}: missing {:?}",
            rule.id(),
            finding.facts.missing()
        );
        assert!(rule.codes().contains(&finding.facts.code), "{}", rule.id());
    }
    findings
}

pub use super::snapshots::{alias, base, without};
