//! Library surface of super-ast: the shared base layer, the Go adapter, the IR and the commands
//! the binary runs.

mod adapters;
pub mod base;
pub mod dart;
pub mod dotnet;
mod check;
pub mod commands;
pub mod go;
pub mod ir;
pub mod java;
pub mod php;
pub mod rust;
pub mod model;
pub mod python;
pub mod ruby;
pub mod swift;
pub mod typescript;
mod store;

pub use commands::convert;
