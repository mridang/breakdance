//! The Go language adapter: turns Go extractor JSON and pkg.go.dev HTML into snapshots and exposes the Go rules.

mod convert;
mod dump;
mod html;
pub mod parser;
mod predeclared;
pub mod rules;
mod text;
