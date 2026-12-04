//! The Python signature grammar: round, square and curly brackets and string literals, read by the
//! shared base scanner.

use crate::base::html::Brackets;

/// The byte offset of the first top-level occurrence of `pat` in a signature part.
pub(super) fn find_top(s: &str, pat: &str) -> Option<usize> {
    Brackets::default().find_top(s, pat)
}
/// The pieces of a parameter list between its top-level commas.
pub(super) fn split_top_commas(s: &str) -> Vec<&str> {
    Brackets::default().split_top(s, ',')
}
/// Offset of the bracket that closes the one at `open`.
pub(super) fn matching_close(s: &str, open: usize) -> Option<usize> {
    Brackets::default().matching_close(s, open)
}

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
