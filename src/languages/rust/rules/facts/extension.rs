//! The extension facts the Rust parser stores on a symbol, such as its exported name or its
//! enabled target features, read back as lists and texts.

use crate::ir::rules::core::symbol::Symbol;

/// A symbol's extension facts, read from the shape the parser stored them in.
pub struct Extension;

impl Extension {
    /// The texts a symbol lists under `key`, or none when it lists none.
    pub fn list(symbol: &Symbol, key: &str) -> Vec<String> {
        symbol
            .shape()
            .attribute(&format!("ext.{key}"))
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default()
    }

    /// The text a symbol records under `key`, when it records one.
    pub fn text(symbol: &Symbol, key: &str) -> Option<String> {
        symbol
            .shape()
            .attribute(&format!("ext.{key}"))
            .and_then(|text| serde_json::from_str(text).ok())
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "extension.test.rs"]
mod tests;
