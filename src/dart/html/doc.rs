//! One parsed `dart doc` page: the parts every reader reads from it, and what it says about the
//! package and its library.

use super::node::Node;

/// A page of the dartdoc site, read from the root of its document.
pub(crate) struct Doc<'a> {
    root: Node<'a>,
}

impl<'a> Doc<'a> {
    const MAIN: &'static str = "#dartdoc-main-content";
    const PACKAGE: &'static str = ".package-name";
    const CRUMB: &'static str = ".self-crumb";
    const DESCRIPTION: &'static str = "meta[name=description]";
    const TYPE_PARAM: &'static str = "h1 .type-parameter";
    const LINK: &'static str = "a[href]";

    /// The page whose document root is `root`.
    pub(crate) fn new(root: Node<'a>) -> Self {
        Self { root }
    }

    /// The main content of the page, which every dartdoc page has.
    pub(crate) fn main(&self) -> Option<Node<'a>> {
        self.root.first(Self::MAIN)
    }

    /// The package name the page gives, when it has a package name element at all.
    pub(crate) fn package_name(&self) -> Option<String> {
        self.root.first(Self::PACKAGE).map(|e| e.read())
    }

    /// The entry file the library breadcrumb names, when it names a Dart file.
    pub(crate) fn entry_file(&self) -> Option<String> {
        self.root
            .first(Self::CRUMB)
            .map(|e| e.read())
            .filter(|e| e.ends_with(".dart"))
    }

    /// The content of the description meta tag, or the empty string.
    pub(crate) fn description(&self) -> String {
        self.root
            .first(Self::DESCRIPTION)
            .and_then(|m| m.attr("content"))
            .unwrap_or("")
            .to_string()
    }

    /// The `href` of every link on the page.
    pub(crate) fn hrefs(&self) -> Vec<String> {
        self.root
            .select(Self::LINK)
            .iter()
            .filter_map(|a| a.attr("href").map(String::from))
            .collect()
    }

    /// The names of the type parameters the page's headings declare.
    pub(crate) fn type_parameter_names(&self) -> Vec<String> {
        self.root
            .select(Self::TYPE_PARAM)
            .iter()
            .filter_map(|p| p.read().split_whitespace().next().map(String::from))
            .collect()
    }
}
