//! The Go language adapter: turns pkg.go.dev HTML into snapshots and exposes the Go rules. `node`
//! reads elements as text with their links, `package_page` reads one package page into the records
//! of `model`, `decl` and `signature` read declaration text, `convert` builds the snapshot, and
//! `ext` writes the JSON the symbols carry.

/// Builds the snapshot from the dump the page readers produce.
mod convert;
/// The declaration readers: functions, methods, types and constant or variable blocks.
mod decl;
/// The single place that writes a symbol's `ext` JSON.
mod ext;
/// The page model: the dump records, the object read from a page and the declaration context.
mod model;
/// The element reader: text with links, and the qualified name each link points at.
mod node;
/// One pkg.go.dev package page read into its package record and warnings.
mod package_page;
/// Entry points that read pkg.go.dev HTML into a snapshot, and the parser it implements.
pub mod parser;
/// The Go breakage rules.
pub mod rules;
/// The text readers for Go types and signatures: scans, lists, signatures and qualification.
mod signature;
