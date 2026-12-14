//! Shared fixtures and helpers for the .NET rule tests.

use breakdance::ir::load::load as load_snapshot;
use breakdance::ir::rule::{Finding, Rule, SnapshotPair};
use breakdance::languages::dotnet::rules::rules;
use breakdance::model::*;
use rusqlite::Connection;

pub const FIXTURE: &str = include_str!("../../fixtures/dotnet/snapshots/leakdemo-dotnet.json");

pub const CLIENT: &str = "Demo.Lib.Client";

pub const CTOR: &str = "Demo.Lib.Client#.ctor(Demo.Lib.ITransport)";

pub const FETCH: &str = "Demo.Lib.Client#Fetch()";

pub const WARM: &str = "Demo.Lib.Client#Warm()";

pub const TRANSPORT: &str = "Demo.Lib.ITransport";

pub const SEND: &str = "Demo.Lib.ITransport#Send()";

pub const RESPONSE: &str = "Demo.Lib.Response";

pub const PLUMBING: &str = "Demo.Lib.Internal.Plumbing";

pub const CACHE: &str = "Demo.Lib.Internal.Cache";

pub fn fixture() -> Snapshot {
    serde_json::from_str(FIXTURE).unwrap()
}

/// Loads both sides into one database and runs every .NET rule. Every finding must fill the
/// fields its change code needs, and its code must be one the rule declares.
pub fn run(old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
    let mut conn = Connection::open_in_memory().unwrap();
    let pair = SnapshotPair {
        old: load_snapshot(&mut conn, old).unwrap(),
        new: load_snapshot(&mut conn, new).unwrap(),
    };
    rules()
        .iter()
        .flat_map(|rule| {
            let codes = rule.codes();
            rule.check(&conn, pair)
                .unwrap()
                .into_iter()
                .inspect(move |finding| {
                    assert!(
                        finding.facts.missing().is_empty(),
                        "{} lacks {:?}",
                        finding.rule,
                        finding.facts.missing()
                    );
                    assert!(
                        codes.contains(&finding.facts.code),
                        "{} reports {:?}, which it does not declare",
                        finding.rule,
                        finding.facts.code
                    );
                })
        })
        .collect()
}

/// The findings of one rule.
pub fn of(id: &str, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
    run(old, new).into_iter().filter(|f| f.rule == id).collect()
}

pub fn sym<'a>(snap: &'a mut Snapshot, id: &str) -> &'a mut Symbol {
    snap.symbols.iter_mut().find(|s| s.id == id).unwrap()
}

pub fn without(snap: &Snapshot, id: &str) -> Snapshot {
    let mut out = snap.clone();
    out.symbols.retain(|s| s.id != id);
    assert_eq!(out.symbols.len() + 1, snap.symbols.len(), "{id} not found");
    out
}

pub fn copy_of(snap: &Snapshot, id: &str) -> Symbol {
    snap.symbols.iter().find(|s| s.id == id).unwrap().clone()
}

pub fn ty(text: &str) -> TypeRef {
    TypeRef {
        text: text.into(),
        origin: Origin::Internal,
        target: None,
        args: vec![],
        nullable: None,
    }
}

pub fn only_one(findings: &[Finding]) -> &Finding {
    assert_eq!(findings.len(), 1, "{findings:?}");
    &findings[0]
}
