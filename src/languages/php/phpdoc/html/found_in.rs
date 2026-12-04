//! The `found in` aside of an article or of a class page: the file and line of a declaration.

use super::element::Element;

/// The `aside.phpdocumentor-element-found-in` element, when the page shows one.
pub(crate) struct FoundIn<'a>(Option<Element<'a>>);

impl<'a> FoundIn<'a> {
    const FILE: &'static str = ".phpdocumentor-element-found-in__file";
    const LINE: &'static str = ".phpdocumentor-element-found-in__line";

    pub(crate) fn new(element: Option<Element<'a>>) -> Self {
        Self(element)
    }

    /// The file the declaration is in, from the `title` of its file link.
    pub(crate) fn file(&self) -> Option<String> {
        self.0
            .as_ref()?
            .first(Self::FILE)?
            .attr("title")
            .map(str::to_string)
    }

    /// The line the declaration starts on.
    pub(crate) fn line(&self) -> Option<u64> {
        self.0
            .as_ref()?
            .first(Self::LINE)?
            .text()
            .parse::<u64>()
            .ok()
    }
}
