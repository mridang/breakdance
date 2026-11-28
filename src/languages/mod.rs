//! One folder per language: the adapter (`mod.rs`), and for php the phpDocumentor XML adapter
//! (`phpdoc.rs`). Shared code stays in `adapters`, `model`, `store` and `check`.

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
