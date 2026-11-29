//! The Ruby language adapter: turns YARD and RBS dumps, and YARD HTML pages, into snapshots, and exposes the Ruby rules.

mod convert;
mod dump;
mod html;
/// The parser entry points: the Ruby language parser and the JSON and HTML adapters.
pub mod parser;
/// The Ruby breaking-change rules.
pub mod rules;
mod text;
