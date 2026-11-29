//! Parser tests for the PHP adapter: the BetterReflection JSON through the public entry point.

use serde_json::json;
use super_ast::model::*;
use super_ast::php::parser::adapt;

mod classes;
mod counts;
mod errors;
mod functions;
mod leaks;
mod types;

/// The emitter JSON sample that the parser tests read.
const SAMPLE: &str = include_str!("../fixtures/php/samples/better-reflection.sample.json");

fn snap() -> Snapshot {
    adapt(SAMPLE).unwrap()
}

fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

/// The leak demo dump that the leak tests read.
const LEAK: &str = include_str!("../fixtures/php/samples/leakdemo.json");
