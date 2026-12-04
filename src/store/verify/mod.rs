//! Losslessness audit: re-reads a revision's raw HTML and checks that every text node is
//! represented somewhere in the stored rows or their `extra_json`.
//!
//! "Represented" means the value is found among the stored text values (exact, or as a substring
//! after whitespace is collapsed). The stored values include the members of each `extra_json`
//! object, flattened by `index.rs`.

mod audit;
mod index;
mod leaf;
mod report;

#[cfg(test)]
mod tests;

pub use audit::audit;
