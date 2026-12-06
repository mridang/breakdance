//! The Go language adapter: turns pkg.go.dev HTML pages into snapshots, and exposes the Go rules.
//! `page` describes a package page as a spec and reads it through views, `decl` reads declaration
//! text, `types` reads type text, and `convert` builds the snapshot from the pages.

/// Builds the snapshot from the package pages.
mod convert;
/// Declaration text read into functions, named types and values.
mod decl;
/// The page spec of a pkg.go.dev package page, and the views over what it reads.
mod page;
/// The parser entry points: the Go language parser and the HTML adapter.
pub mod parser;
/// The Go breakage rules.
pub mod rules;
/// Go type text qualified and read into type references.
mod types;
