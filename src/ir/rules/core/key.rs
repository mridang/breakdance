//! The pairing key of a language: the text two qualified names must share to name one symbol. A
//! snapshot is indexed by its keys, so the symbols of the old and the new snapshot pair when their
//! names have the same key, while every finding still prints the name as the snapshot declares it.

use std::borrow::Cow;

/// How a language reads a qualified name when it pairs symbols across two snapshots.
pub(crate) type Key = for<'a> fn(&'a str) -> Cow<'a, str>;

/// The key of a language that compares names exactly, which is every language but PHP.
pub(crate) fn exact(name: &str) -> Cow<'_, str> {
    Cow::Borrowed(name)
}
