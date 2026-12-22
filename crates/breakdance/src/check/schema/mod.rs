//! Typed schema and statements of the in-memory reachability database: the normalised
//! API-surface tables, the derivations that classify symbols, and the shortest-path walk.
//!
//! Symbol ids are the snapshot's stable ids. `symbol.internal` is the effective flag (snapshot
//! flag, policy markers, language defaults); `symbol.marked` is 1 when the symbol or an ancestor
//! carries a public_api_marker. `node` is a type node: the symbol id when the TypeRef resolves
//! (target), otherwise `ext:<text>`; `node.allowed` is 1 for an external type the policy's
//! allow_external globs accept. `edge.kind` is `mention` (symbol -> type it names directly: ty,
//! params, returns, throws, bounds, supertypes), `arg` (type -> generic argument) or `member`
//! (symbol -> public member). `config.explicit` is 1 when the policy lists public_api_markers.

mod columns;
mod create;
mod derive;
mod insert;
mod names;
mod paths;

pub use create::create;
pub use derive::derive;
pub use insert::{SymbolRow, insert_config, insert_edge, insert_node, insert_symbol};
pub use names::{KIND_ARG, KIND_MENTION};
pub use paths::paths;
