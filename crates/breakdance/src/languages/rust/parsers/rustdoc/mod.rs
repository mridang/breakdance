//! The rustdoc reader: the HTML pages stable `cargo doc --no-deps --lib` writes for one crate, and
//! the source pages that show each file with its line numbers.

/// One rustdoc page: its spec, and the views that give its values their Rust meaning.
pub(in crate::languages::rust) mod page;
/// A rustdoc source page: the source of one file with a number on each line.
pub(in crate::languages::rust) mod source_page;
