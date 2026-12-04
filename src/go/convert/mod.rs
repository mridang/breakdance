//! Conversion from Go dumps into model snapshots, split by the kind of symbol being produced.

mod context;
mod ext;
mod function;
mod members;
mod module;
mod origin;
mod package;
mod signature;
mod snapshot;
mod symbol;
mod type_ref;
mod types;
mod value;

pub use snapshot::snapshot_from_dump;
