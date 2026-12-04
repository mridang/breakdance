//! The Swift language adapter: turns DocC HTML pages into snapshots and exposes the Swift
//! breaking-change rules.

mod convert;
mod dump;
mod ext;
mod html;
pub mod parser;
pub mod rules;
