//! Tables of the normalised IR (`ir_` prefix), kept in the same SQLite file as the store but
//! separate from it. Every normalised column sits next to the raw word it was derived from
//! (`kind` / `source_kind`, `visibility` / `source_visibility`, `modifier` / `source_keyword`,
//! `param_kind` / `source_kind`), so a snapshot can be read back exactly as it was written.
//! Every type reference is a row of `ir_type` with its arguments in `ir_type_arg`; the holders
//! (symbol, parameter, return, throws, bound, supertype) point at it. Typed row structs read the
//! rows back.

mod helpers;
mod idents;
mod queries;
mod rows;
mod tables;

#[cfg(test)]
mod tests;

pub use idents::*;
pub use queries::*;
pub use rows::*;
pub use tables::create;
