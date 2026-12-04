//! One declaration of a file: a class-like, function or constant element, with the file it is in.

use super::element::Element;
use crate::model::Location;

/// A declaration element and the path of the file that holds it.
#[derive(Clone, Copy)]
pub(crate) struct Declaration<'a> {
    file: &'a str,
    element: &'a Element,
}

impl<'a> Declaration<'a> {
    pub(crate) fn new(file: &'a str, element: &'a Element) -> Self {
        Self { file, element }
    }

    /// The path of the file the declaration is in.
    pub(crate) fn file(&self) -> &'a str {
        self.file
    }

    pub(crate) fn element(&self) -> &'a Element {
        self.element
    }

    /// The tag name of the declaration, such as `class` or `function`.
    pub(crate) fn kind(&self) -> &'a str {
        self.element.name()
    }

    /// The fully qualified name with its leading backslash dropped. It is the full name when the
    /// project gives one, and the namespace and name joined otherwise.
    pub(crate) fn full_name(&self) -> String {
        let full = self.element.child_text("full_name");
        let full = if full.is_empty() {
            format!(
                "{}\\{}",
                self.element.attr("namespace"),
                self.element.child_text("name")
            )
        } else {
            full
        };
        full.trim_start_matches('\\').to_string()
    }

    /// The last segment of the fully qualified name.
    pub(crate) fn short_name(&self) -> String {
        self.full_name()
            .rsplit('\\')
            .next()
            .unwrap_or_default()
            .to_string()
    }

    pub(crate) fn location(&self) -> Option<Location> {
        self.element.location(self.file)
    }
}
