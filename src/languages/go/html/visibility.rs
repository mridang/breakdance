//! Whether a package is part of the public API or only reachable from inside its module.

/// The visibility of a package. A path with an `internal` segment is internal, all others public.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    Public,
    Internal,
}

impl Visibility {
    /// The visibility word the dump records for a package with the given import path.
    pub fn of_path(path: &str) -> Self {
        if path.split('/').any(|segment| segment == "internal") {
            Self::Internal
        } else {
            Self::Public
        }
    }

    /// The word the dump stores for this visibility.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Internal => "internal",
        }
    }
}
