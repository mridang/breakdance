//! A type as the snapshot wrote it, such as `std::fmt::Debug`, with the names the rules compare.

/// A written type, borrowed from the snapshot.
#[derive(Clone, Copy)]
pub struct WrittenType<'a> {
    text: &'a str,
}

impl<'a> WrittenType<'a> {
    /// The std traits that `#[derive]` writes, by last path segment.
    const DERIVABLE: [&'static str; 9] = [
        "Clone",
        "Copy",
        "Debug",
        "Default",
        "Hash",
        "PartialEq",
        "Eq",
        "PartialOrd",
        "Ord",
    ];

    /// Wraps the text the snapshot wrote for a type.
    pub fn new(text: &'a str) -> Self {
        Self { text }
    }

    /// The name two written types are compared by: the [`name`](Self::name) of `text`.
    pub fn key(text: &str) -> &str {
        WrittenType::new(text).name()
    }

    /// The type as written.
    pub fn text(&self) -> &'a str {
        self.text
    }

    /// The last path segment with the generic arguments dropped, so `std::fmt::Debug` and
    /// `core::fmt::Debug` both give `Debug`.
    pub fn name(&self) -> &'a str {
        let text = self.text;
        let base = text.split('<').next().unwrap_or(text);
        base.rsplit("::").next().unwrap_or(base).trim()
    }

    /// Whether the path names a crate other than std, core or alloc.
    pub fn is_crate_path(&self) -> bool {
        let text = self.text;
        text.contains("::")
            && !text.starts_with("std::")
            && !text.starts_with("core::")
            && !text.starts_with("alloc::")
    }

    /// Whether the type is a std trait that `#[derive]` writes.
    pub fn is_derivable(&self) -> bool {
        Self::DERIVABLE.contains(&self.name())
    }
}
