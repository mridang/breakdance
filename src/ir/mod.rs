//! Normalised IR: the snapshot's facts as typed `ir_` tables with normalised vocabulary columns
//! stored beside the raw words. Added alongside the diff engine, the Cozo rules and the store,
//! which it does not change. Not yet wired to the CLI, so the public items are used by tests
//! only.

#![allow(dead_code)]

pub mod load;
pub mod object_removed;
pub mod rule;
pub mod schema;
pub mod vocab;
