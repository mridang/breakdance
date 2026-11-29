//! Rustdoc JSON conversion of SUPPORTED_FORMAT_VERSION.


/// The only rustdoc JSON `format_version` this adapter understands.
pub(crate) const SUPPORTED_FORMAT_VERSION: u64 = 61;
pub(crate) const BUILTIN_CRATES: &[&str] = &["std", "core", "alloc", "proc_macro", "test"];
