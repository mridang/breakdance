//! Breaking-change rule tests for the PHP adapter, through the public rules and IR APIs.

use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, SnapshotPair};
use breakdance::languages::php::rules::rules;
use breakdance::model::{
    Kind, Param as ModelParam, ParamKind, SCHEMA_VERSION, Signature as ModelSignature, Snapshot,
    SourceInfo, Supertype, Symbol, TypeRef, Visibility as Vis,
};
use rusqlite::Connection;

mod builders;
mod catalogue;
mod enums;
mod helpers;
mod parameters;
mod relations;
mod removals;
mod scenarios_1;
mod scenarios_2;
mod scenarios_3;
mod scenarios_4;
mod scenarios_5;
mod scenarios_6;
mod scenarios_7;
mod types;
mod values;
mod visibility;

use builders::*;
use helpers::*;

/// One positive scenario: the rule id, the old and new symbols, the symbol it is about and the
/// message the rule must report for it.
type Scenario = (
    &'static str,
    Vec<Symbol>,
    Vec<Symbol>,
    &'static str,
    &'static str,
);

/// One positive scenario per rule: the old and new snapshots and the one finding expected.
fn scenarios() -> Vec<Scenario> {
    let mut all = Vec::new();
    all.extend(scenarios_1::scenarios_1());
    all.extend(scenarios_2::scenarios_2());
    all.extend(scenarios_3::scenarios_3());
    all.extend(scenarios_4::scenarios_4());
    all.extend(scenarios_5::scenarios_5());
    all.extend(scenarios_6::scenarios_6());
    all.extend(scenarios_7::scenarios_7());
    all
}
