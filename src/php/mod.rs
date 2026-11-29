//! The PHP language adapter: turns the phpDocumentor `structure.xml`, the BetterReflection JSON
//! and phpDocumentor HTML into snapshots, and exposes the PHP breaking-change rules.

pub mod parser;
pub mod phpdoc;
pub mod rules;

mod json;
