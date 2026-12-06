//! Loads a snapshot into an in-memory SQLite database and runs the two leak checks.
//!
//! Reporting rule: a finding is attributed to the public-API symbol whose OWN signature (type,
//! parameters, return, throws, bounds, supertypes) starts the shortest path to the leaked type.
//! The walk does not pass through other public-API symbols (they report their own leaks), so
//! enclosing classes and packages that merely inherit the reach are not reported. It does pass
//! through hidden (non-public-API) symbols, so a dependency type exposed behind a leaked internal
//! type is still found. An internal leak is reported for the first hidden symbol on a path only.
//! `all_reaching` lifts both restrictions and gives the raw closure.

mod classify;
mod edges;
mod load;
mod run;
#[cfg(test)]
mod tests;

pub use run::check;
