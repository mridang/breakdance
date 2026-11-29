//! Losslessness audit: re-reads a revision's raw blob and checks that every JSON leaf (or HTML
//! text node) is represented somewhere in the stored rows or their `extra_json`.
//!
//! "Represented" means the value is found among the stored text values (exact, or as a substring
//! after whitespace is collapsed). `null` and `false` carry no content and always count as
//! represented. A number must appear as a whole token. A `true` flag counts when its key name
//! (without an `is`/`has` prefix) appears as a stored word, such as a modifier or annotation.

mod audit;
mod index;
mod leaf;
mod report;

#[cfg(test)]
mod tests;

pub use audit::audit;
