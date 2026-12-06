//! Library surface of breakdance: the shared base layer, the per-language adapters under
//! `languages`, the IR and the commands the binary runs.

mod adapters;
pub mod base;
mod check;
pub mod commands;
pub mod ir;
pub mod languages;
pub mod model;
pub mod reporters;
mod store;

pub use commands::convert;

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
