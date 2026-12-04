//! The symbol-graph shapes that DocC HTML pages are rendered into. The converter reads these typed
//! values; nothing is parsed from JSON.

mod availability;
mod graph;
mod relationship;
mod signature;
mod symbol;

pub(crate) use availability::{Availability, Version};
pub(crate) use graph::{Graph, Meta, ModuleInfo, Ver};
pub(crate) use relationship::Rel;
pub(crate) use signature::{GConstraint, GParam, Generics};
pub(crate) use symbol::{Doc, DocLine, Frag, Ident, KindInfo, Sym};
