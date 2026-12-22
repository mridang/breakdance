//! The rustdoc pages of the `changes` fixture crate before and after the changes the Rust rule
//! tests check (generated with `cargo doc --no-deps` from tests/fixtures/rust/changes).

use breakdance::ir::rule::Finding;

/// The pages of the old version of the `changes` crate.
pub const OLD: &[&str] = &[
    include_str!("../../fixtures/rust/changes/old/html/index.html"),
    include_str!("../../fixtures/rust/changes/old/html/constant.VALUE.html"),
    include_str!("../../fixtures/rust/changes/old/html/struct.Assoc.html"),
    include_str!("../../fixtures/rust/changes/old/html/struct.G7.html"),
    include_str!("../../fixtures/rust/changes/old/html/struct.NonExhRemoved.html"),
    include_str!("../../fixtures/rust/changes/old/html/trait.AssocBound.html"),
    include_str!("../../fixtures/rust/changes/old/html/trait.DefaultAdded.html"),
];

/// The pages of the new version of the `changes` crate.
pub const NEW: &[&str] = &[
    include_str!("../../fixtures/rust/changes/new/html/index.html"),
    include_str!("../../fixtures/rust/changes/new/html/constant.VALUE.html"),
    include_str!("../../fixtures/rust/changes/new/html/struct.Assoc.html"),
    include_str!("../../fixtures/rust/changes/new/html/struct.G7.html"),
    include_str!("../../fixtures/rust/changes/new/html/struct.NonExhRemoved.html"),
    include_str!("../../fixtures/rust/changes/new/html/trait.AssocBound.html"),
    include_str!("../../fixtures/rust/changes/new/html/trait.DefaultAdded.html"),
];

/// Every finding of the Rust rules and the complete comparison between the two versions.
pub fn changes() -> Vec<Finding> {
    super::html_findings(OLD, NEW)
}

/// The findings of `rule` about the symbol `symbol`.
pub fn found<'a>(findings: &'a [Finding], rule: &str, symbol: &str) -> Vec<&'a Finding> {
    findings
        .iter()
        .filter(|f| f.rule == rule && f.symbol == symbol)
        .collect()
}
