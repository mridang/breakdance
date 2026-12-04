//! The identity of a package read from its page: import path, package name and visibility.

use super::visibility::Visibility;

/// Who a package is: its import path, its name and whether it is internal.
pub struct Identity {
    pub path: String,
    pub name: String,
    pub visibility: Visibility,
}

impl Identity {
    /// The identity of the package at the import path, with its visibility worked out from it.
    pub fn new(path: String, name: String) -> Self {
        let visibility = Visibility::of_path(&path);
        Self {
            path,
            name,
            visibility,
        }
    }
}
