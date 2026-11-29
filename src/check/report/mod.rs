//! Findings and their text / JSON rendering.

use serde::Serialize;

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
}
