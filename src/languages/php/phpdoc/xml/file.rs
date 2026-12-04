//! One `file` element of a `structure.xml`: the declarations of one source file.

use super::declaration::Declaration;
use super::element::Element;

/// One source file of the project, with the path it was read from.
#[derive(Clone, Copy)]
pub(crate) struct File<'a> {
    element: &'a Element,
}

impl<'a> File<'a> {
    pub(crate) fn new(element: &'a Element) -> Self {
        Self { element }
    }

    /// The path of the file, as the project recorded it.
    pub(crate) fn path(&self) -> &'a str {
        self.element.attr("path")
    }

    /// Every declaration of the file, in document order.
    pub(crate) fn declarations(self) -> impl Iterator<Item = Declaration<'a>> {
        let path = self.path();
        self.element
            .children()
            .iter()
            .map(move |node| Declaration::new(path, node))
    }
}
