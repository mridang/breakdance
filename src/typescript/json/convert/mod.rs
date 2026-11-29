//! Pass one and pass two of the TypeDoc conversion: ids, type references, signatures and symbol emission.

use super::*;

mod base;
mod context;
mod emit;
mod emit_accessor;
mod emit_callable;
mod emit_decl;
mod index;
mod members;
mod origin;
mod signature;
mod symbol_fields;
mod tr;

pub(crate) use context::*;
