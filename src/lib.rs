//! Library surface of super-ast: the shared base layer, the Go adapter, the IR and the commands
//! the binary runs.

mod adapters;
pub mod base;
mod check;
pub mod commands;
pub mod dart;
pub mod dotnet;
pub mod go;
pub mod ir;
pub mod java;
pub mod model;
pub mod php;
pub mod python;
pub mod ruby;
pub mod rust;
mod store;
pub mod swift;
pub mod typescript;

pub use commands::convert;
