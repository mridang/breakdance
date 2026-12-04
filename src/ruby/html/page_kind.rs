//! The kind of a YARD page: a class or a module.

/// Whether a page documents a class or a module.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PageKind {
    Class,
    Module,
}

impl PageKind {
    /// The word the entry's kind carries.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Class => "class",
            Self::Module => "module",
        }
    }

    /// The kind and the name from a page title such as `Class: Rich`. The name is one word; any
    /// other title names no class or module.
    pub(crate) fn from_title(title: &str) -> Option<(Self, String)> {
        let (kind, name) = if let Some(n) = title.strip_prefix("Class: ") {
            (Self::Class, n)
        } else if let Some(n) = title.strip_prefix("Module: ") {
            (Self::Module, n)
        } else {
            return None;
        };
        let name = name.trim();
        (!name.is_empty() && !name.contains(' ')).then(|| (kind, name.to_string()))
    }
}

#[cfg(test)]
#[path = "page_kind.test.rs"]
mod tests;
