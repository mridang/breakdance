//! The Swift language adapter: turns DocC's pages into snapshots, and exposes the Swift rules.
//! `parsers` holds one folder per DocC generator that reads its output, `model` is the page model
//! those readers fill, `decl` reads a declaration's tokens, `types` reads type text, and `convert`
//! builds the snapshot from the pages.

/// Builds the snapshot from the pages.
mod convert;
/// The declaration of a symbol: its introducer, modifiers, generics, parameters and types.
mod decl;
/// The page model: one documented page, as a reader fills it.
mod model;
/// The parser entry points: the Swift language parser and the adapters for each input format.
pub mod parser;
/// The readers of the input, one folder per documentation generator.
mod parsers;
/// The Swift breaking-change rules, one struct per rule.
pub mod rules;
/// Swift type text read into type references.
mod types;
