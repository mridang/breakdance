//! The per-language adapters: each reads one documentation tool's output into a snapshot,
//! and carries the rules that language's checks use.

pub mod dart;
pub mod dotnet;
pub mod go;
pub mod java;
pub mod php;
pub mod python;
pub mod ruby;
pub mod rust;
pub mod swift;
pub mod typescript;
