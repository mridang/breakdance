//! Library surface of super-ast: the shared base layer, the Go adapter, the IR and the commands the binary runs.

mod adapters;
pub mod base;
mod check;
pub mod commands;
pub mod go;
pub mod ir;
mod languages;
pub mod model;
mod store;

pub use commands::convert;
