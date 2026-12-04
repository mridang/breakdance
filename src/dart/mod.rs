//! The Dart language adapter: turns `dart doc` HTML pages into snapshots, and exposes the Dart
//! rules.

mod builtins;
mod html;
mod package;
pub mod parser;
pub mod rules;
mod symbols;
