//! Shared fixtures and helpers for the Rust adapter and rule tests.

use super_ast::model::{Snapshot, Symbol};

pub const SAMPLE: &str = include_str!("../../fixtures/rust/samples/sample_api.json");

pub fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing symbol {id}"))
}
