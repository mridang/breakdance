//! The `project` element of a `structure.xml`: its `file` elements hold the declarations.

use super::element::Element;
use super::file::File;

/// The project: the root element the files are read from.
pub(crate) struct Project<'a> {
    root: &'a Element,
}

impl<'a> Project<'a> {
    pub(crate) fn new(root: &'a Element) -> Self {
        Self { root }
    }

    /// The `file` elements of the project, in document order.
    pub(crate) fn files(&self) -> impl Iterator<Item = File<'a>> {
        let root: &'a Element = self.root;
        root.all("file").map(File::new)
    }
}
