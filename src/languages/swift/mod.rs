//! The Swift language adapter: turns DocC HTML pages into snapshots and exposes the Swift
//! breaking-change rules. `node` wraps the rendered elements, `symbol_page` reads each page into
//! the page model in `model`, `graphs` turns the pages into symbol graphs, `convert` builds the
//! snapshot, `signature` reads declaration text and `ext` is the one place that writes JSON.

/// Builds the snapshot from the symbol graphs: symbols, ids, parents and relationships.
mod convert;
/// The single place that builds `Symbol.ext` JSON.
mod ext;
/// Turns the page models into the symbol graphs the converter reads.
mod graphs;
/// The typed values: the symbol-graph shapes the converter reads, and the page model.
mod model;
/// The element wrapper every page reader selects through.
mod node;
/// Entry points that read DocC HTML pages into a Swift snapshot.
pub mod parser;
/// The Swift breaking-change rules, one struct per rule.
pub mod rules;
/// The text readers for declarations: type names, parameters, tails, generics and kinds.
mod signature;
/// The DocC page reader: one rendered symbol or module page, read into its page model.
mod symbol_page;
