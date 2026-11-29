//! The Dart language adapter: turns the Dart analyzer JSON dump and `dart doc` HTML pages into snapshots, and exposes the Dart rules.

mod html;
mod json;
pub mod parser;
pub mod rules;
