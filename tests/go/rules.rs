//! Breaking-change rule tests for the Go adapter, through the public rules and IR APIs.

use std::collections::BTreeMap;
use super_ast::ir::load::load;
use super_ast::languages::go::rules::rules;
use super_ast::model::{
    Kind, Location, Origin, Param as ModelParam, ParamKind, SCHEMA_VERSION, Signature, Snapshot,
    SourceInfo, Symbol as ModelSymbol, TypeRef, Visibility,
};

mod api;
mod api_removal;
mod constants;
mod interfaces;
mod queries;
mod snapshots;
mod symbols;
mod values;

pub use snapshots::*;
pub use symbols::*;
