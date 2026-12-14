//! Unit tests for the leak engine: shared fixtures and runners.

use super::check;
use crate::check::policy::Policy;
use crate::check::report::{Finding, RULE_DEPENDENCY, RULE_INTERNAL};
use crate::model::Snapshot;

mod explicit;
mod language;
mod leakdemo;

const LANGS: [(&str, &str); 10] = [
    (
        "java",
        include_str!("../../../../tests/fixtures/java/snapshots/leakdemo-java.json"),
    ),
    (
        "dotnet",
        include_str!("../../../../tests/fixtures/dotnet/snapshots/leakdemo-dotnet.json"),
    ),
    (
        "php",
        include_str!("../../../../tests/fixtures/php/snapshots/leakdemo-php.json"),
    ),
    (
        "python",
        include_str!("../../../../tests/fixtures/python/snapshots/leakdemo-python.json"),
    ),
    (
        "ruby",
        include_str!("../../../../tests/fixtures/ruby/snapshots/leakdemo-ruby.json"),
    ),
    (
        "typescript",
        include_str!("../../../../tests/fixtures/typescript/snapshots/leakdemo-typescript.json"),
    ),
    (
        "go",
        include_str!("../../../../tests/fixtures/go/snapshots/leakdemo-go.json"),
    ),
    (
        "rust",
        include_str!("../../../../tests/fixtures/rust/snapshots/leakdemo-rust.json"),
    ),
    (
        "swift",
        include_str!("../../../../tests/fixtures/swift/snapshots/leakdemo-swift.json"),
    ),
    (
        "dart",
        include_str!("../../../../tests/fixtures/dart/snapshots/leakdemo-dart.json"),
    ),
];

fn snap(json: &str) -> Snapshot {
    serde_json::from_str(json).unwrap()
}

fn run(json: &str, policy: &str, all: bool) -> Vec<Finding> {
    let findings = check(&snap(json), &Policy::parse(policy).unwrap(), all).unwrap();
    for finding in &findings {
        let facts = &finding.facts;
        assert!(
            facts.missing().is_empty(),
            "{}: {:?}",
            finding.symbol,
            facts.missing()
        );
    }
    findings
}
