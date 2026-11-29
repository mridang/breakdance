//! The snapshot root: one package, its symbols and the items the adapter could not map.

use super::symbol::Symbol;
use serde::{Deserialize, Serialize};

/// Version of the snapshot format.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// One analysed package: its symbols and the items the adapter could not map.
pub struct Snapshot {
    pub schema_version: u32,
    pub language: String,
    /// Package, crate, module or assembly name.
    pub package: String,
    pub source: SourceInfo,
    pub symbols: Vec<Symbol>,
    pub unresolved: Vec<Unresolved>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// The tool that produced the snapshot.
pub struct SourceInfo {
    pub tool: String,
    pub tool_version: Option<String>,
    /// Version of the input format, when the tool declares one.
    pub format_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// An item the adapter could not map, with the reason.
pub struct Unresolved {
    pub symbol: Option<String>,
    pub reason: String,
}
