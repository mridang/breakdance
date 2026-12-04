//! Query-plan tests for the rule queries: each one reads a snapshot through an index, never a full
//! scan.

use crate::common::*;
use super_ast::languages::rust::rules::{attribute_query, modifier_query, relation_query};

#[test]
fn the_rust_queries_read_one_snapshot_through_an_index() {
    for query in [modifier_query(1), attribute_query(1), relation_query(1)] {
        let plan = plan_details(query);
        assert!(!plan.contains("SCAN ir_symbol"), "full scan: {plan}");
        assert!(plan.contains("ir_symbol_snapshot"), "plan: {plan}");
    }
}
