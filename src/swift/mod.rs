//! The Swift language adapter: turns SwiftPM symbol graphs and DocC HTML pages into snapshots and
//! exposes the Swift breaking-change rules.

mod convert;
mod dump;
mod html;
pub mod parser;
pub mod rules;
