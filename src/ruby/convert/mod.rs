//! Conversion from the Ruby dump into model snapshots: names, types, signatures and the merge of
//! YARD with RBS.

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
mod rbs_decl;
mod rbs_method;
mod rbs_namespace;
mod rbs_params;
mod rbs_tparams;
mod signature;
mod signature_rbs;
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
