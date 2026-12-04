//! The heading of a class page: the simple name and kind from its title, and the package from the
//! page's `description` meta tag.

use super::node::Node;
use crate::languages::java::dump::TypeKind;

/// The heading of a class page.
pub(crate) struct ClassHeading {
    pub(crate) kind: TypeKind,
    /// The simple name, the last word of the title.
    pub(crate) simple_name: String,
    /// The package, empty for the unnamed package.
    pub(crate) package: String,
}

impl ClassHeading {
    const HEADING: &'static str = "div.header h1";
    const PACKAGE_META: &'static str = "meta[name=description]";

    /// The package-qualified name, which is the simple name in the unnamed package.
    pub(crate) fn qualified_name(&self) -> String {
        match self.package.as_str() {
            "" => self.simple_name.clone(),
            package => format!("{package}.{}", self.simple_name),
        }
    }

    /// Reads the heading from the page root, or None when the page has no titled heading.
    pub(crate) fn read(root: Node<'_>) -> Option<Self> {
        let title = root.first(Self::HEADING)?.attr("title")?;
        Some(Self {
            kind: Self::kind_of(title),
            simple_name: title.split_whitespace().next_back()?.to_string(),
            package: Self::package(root),
        })
    }

    /// The package from the `description` meta tag ("declaration: package: demo, class: X").
    fn package(root: Node<'_>) -> String {
        root.first(Self::PACKAGE_META)
            .and_then(|m| m.attr("content"))
            .and_then(|c| c.split_once("package: ").map(|(_, r)| r))
            .and_then(|r| r.split(',').next())
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty() && p != "unnamed package")
            .unwrap_or_default()
    }

    /// The kind a heading's title names ("Interface Shapes").
    fn kind_of(title: &str) -> TypeKind {
        if title.starts_with("Annotation") {
            TypeKind::AnnotationType
        } else if title.starts_with("Enum") {
            TypeKind::Enum
        } else if title.starts_with("Record") {
            TypeKind::Record
        } else if title.starts_with("Interface") {
            TypeKind::Interface
        } else {
            TypeKind::Class
        }
    }
}
