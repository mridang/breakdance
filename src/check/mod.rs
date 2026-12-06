//! `breakdance check`: applies a policy to a snapshot and reports public-API leaks.
//!
//! Two rules: `dependency_leak` (a public-API symbol reaches an external type the policy does not
//! allow) and `internal_leak` (it reaches a symbol of the library that is not public API).

pub mod engine;
pub mod policy;
pub mod report;
pub mod schema;

pub use engine::check;
pub use policy::Policy;
