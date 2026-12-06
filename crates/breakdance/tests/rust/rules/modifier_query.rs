//! Query-plan tests for the rule queries: each one reads a snapshot through an index, never a full
//! scan.

use crate::common::*;
use breakdance::languages::rust::rules::{AttributeQuery, ModifierQuery, RelationQuery};

#[test]
fn the_rust_queries_read_one_snapshot_through_an_index() {
    for query in [
        ModifierQuery::for_snapshot(1),
        AttributeQuery::for_snapshot(1),
        RelationQuery::for_snapshot(1),
    ] {
        let plan = plan_details(query);
        assert!(!plan.contains("SCAN ir_symbol"), "full scan: {plan}");
        assert!(plan.contains("ir_symbol_snapshot"), "plan: {plan}");
    }
}
