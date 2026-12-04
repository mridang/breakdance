//! Language-agnostic API snapshot. Every adapter converts its tool's HTML or XML output into this.
//!
//! Rules for adapters:
//! - `Symbol::id` must be stable across runs and versions: a qualified path built from names
//!   only (never from tool-internal numeric ids), e.g. `com.acme.Foo#bar(int,String)`.
//! - Types are kept as written (`TypeRef::text`); resolve `origin`/`target` when the input
//!   allows it, otherwise leave `Origin::Unknown`.
//! - Anything with no shared slot goes into `Symbol::ext`, never dropped silently.
//! - Anything the adapter could not map is recorded in `Snapshot::unresolved`.

mod kind;
mod signature;
mod snapshot;
mod symbol;
mod types;

pub use kind::{Kind, Visibility};
pub use signature::{Param, ParamKind, Signature};
pub use snapshot::{SCHEMA_VERSION, Snapshot, SourceInfo, Unresolved};
pub use symbol::{Deprecation, Location, Symbol};
pub use types::{Origin, Supertype, TypeParam, TypeRef};
