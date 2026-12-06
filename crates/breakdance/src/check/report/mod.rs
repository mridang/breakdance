//! Findings and their text / JSON rendering.

use crate::model::{Location, Snapshot, Symbol};
use serde::Serialize;
use std::collections::HashMap;

mod json;
#[cfg(test)]
mod tests;
mod text;

pub use json::json;
pub use text::text;

/// Rule name of a dependency leak.
pub const RULE_DEPENDENCY: &str = "dependency_leak";
/// Rule name of an internal leak.
pub const RULE_INTERNAL: &str = "internal_leak";

#[derive(Debug, Clone, Serialize, PartialEq)]
/// A leak found for one public-API symbol.
pub struct Finding {
    pub rule: String,
    /// The public-API symbol that exposes the type.
    pub symbol: String,
    pub exposed: String,
    pub origin: String,
    /// Shortest path from `symbol` to the exposed type.
    pub path: Vec<String>,
    /// Policy line that would allow the type (dependency leaks only).
    pub hint: Option<String>,
    /// The file that declares `symbol`, or its nearest ancestor with a location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The line in `file`, when the source gives one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

impl Finding {
    /// The same finding, placed where `locator` finds its public symbol. A finding whose symbol
    /// has no location, and no ancestor with one, keeps the location it had.
    pub fn located_by(self, locator: &Locator) -> Finding {
        match locator.location(&self.symbol) {
            Some(location) => Finding {
                file: Some(location.file.clone()),
                line: location.line,
                ..self
            },
            None => self,
        }
    }
}

/// Finds where the symbols of one snapshot are declared, falling back to the nearest ancestor
/// that has a location.
pub struct Locator<'a> {
    symbols: HashMap<&'a str, &'a Symbol>,
}

impl<'a> Locator<'a> {
    /// A locator over the symbols of `snapshot`. Of two symbols with one id, the first is kept.
    pub fn new(snapshot: &'a Snapshot) -> Self {
        Self {
            symbols: snapshot
                .symbols
                .iter()
                .rev()
                .map(|symbol| (symbol.id.as_str(), symbol))
                .collect(),
        }
    }

    /// The location of the symbol with this id, or of its nearest ancestor with one. None when
    /// neither the symbol nor any ancestor the snapshot declares has a location.
    pub fn location(&self, id: &str) -> Option<&'a Location> {
        self.climb(id, self.symbols.len())
    }

    /// The location of the symbol or of its ancestors, climbing at most `steps` parents so a
    /// cycle of parents ends the walk.
    fn climb(&self, id: &str, steps: usize) -> Option<&'a Location> {
        let symbol = self.symbols.get(id)?;
        match (&symbol.location, symbol.parent.as_deref()) {
            (Some(location), _) => Some(location),
            (None, Some(parent)) if steps > 0 => self.climb(parent, steps - 1),
            (None, _) => None,
        }
    }
}
