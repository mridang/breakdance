//! Griffe JSON to snapshot conversion: the walk over the dump's modules, classes and functions, and
//! the
//! names, types, visibility and inherited members each symbol carries.

mod alias;
mod attribute;
mod class;
mod class_emit;
mod deprecation;
mod exports;
mod function;
mod helpers;
mod inherit;
mod module;
mod names;
mod origin;
mod resolve;
mod signature;
mod snapshot;
mod symbol;
mod text;
mod text_containers;
mod text_operators;
mod type_params;
mod type_ref;

use crate::model::*;
use anyhow::{Result, anyhow, bail};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

use helpers::*;
use names::*;
use signature::*;
pub(super) use snapshot::adapt_value;
use symbol::*;

/// The state of one conversion: the dump's index, the symbols and problems found so far, and the
/// type
/// parameters in scope.
pub(super) struct Ctx<'a> {
    pub(super) roots: Vec<String>,
    pub(super) index: BTreeMap<String, &'a Value>,
    pub(super) out: Vec<Symbol>,
    pub(super) unresolved: Vec<Unresolved>,
    pub(super) unsupported: BTreeSet<String>,
    /// Type parameter names of the symbols being emitted, innermost last.
    pub(super) tparams: Vec<Vec<String>>,
}
