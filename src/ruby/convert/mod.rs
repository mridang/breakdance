//! Conversion from the Ruby input, YARD's objects, into model snapshots: names, types, signatures
//! and the extension fields each symbol keeps.

mod aliases;
mod attributes;
mod builtins;
mod context;
mod docs;
mod ext;
mod filter;
mod finish;
mod merge;
mod methods;
mod namespace;
mod origin;
mod prepare;
mod propagate;
mod signature;
mod signature_yard;
mod snapshot;
mod supertypes;
mod type_ref;
mod union;
mod yard;
mod yard_consts;
mod yard_members;
mod yard_params;

pub(crate) use snapshot::snapshot_from;
