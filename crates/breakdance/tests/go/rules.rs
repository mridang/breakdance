//! Breaking-change rule tests for the Go adapter, through the public rules and IR APIs.

use breakdance::ir::load::load;
use breakdance::ir::taxonomy::Code;
use breakdance::languages::go::rules::rules;
use breakdance::model::{
    Kind, Location, Origin, Param as ModelParam, ParamKind, SCHEMA_VERSION, Signature, Snapshot,
    SourceInfo, Symbol as ModelSymbol, TypeRef, Visibility,
};
use std::collections::BTreeMap;

mod api;
mod api_removal;
mod constants;
mod derived_rows;
mod gopages;
mod interface_embedding;
mod interfaces;
mod queries;
mod removed_containers;
mod snapshots;
mod symbols;
mod value_files;
mod values;

pub use snapshots::*;
pub use symbols::*;
