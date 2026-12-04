//! The header of one TypeDoc page: the declaration it documents, its owner, id and title labels.

use super::element::Element;
use super::labels::Labels;
use super::page_kind::PageKind;

/// What a page's title and breadcrumb name: the declaration it documents and where it sits.
pub(crate) struct PageHeader {
    pub(crate) kind: PageKind,
    pub(crate) name: String,
    /// Names above this declaration in the breadcrumb (its namespace or module).
    pub(crate) owner: Vec<String>,
    /// Symbol id of the declaration, `Ns.Name` for a namespace member.
    pub(crate) id: String,
    /// `<T extends X>` as printed after the name in the title.
    pub(crate) generics: Option<String>,
    pub(crate) is_abstract: bool,
    pub(crate) is_const: bool,
    /// Every tag label printed in the title (`Abstract`, `Const`, `Internal`...).
    pub(crate) labels: Labels,
}

impl PageHeader {
    const TITLE: &'static str = "div.tsd-page-title h1";
    const CRUMBS: &'static str = "div.tsd-page-title ul.tsd-breadcrumb li";

    /// Reads the header from the page root; none when the title announces no declaration.
    pub(crate) fn read(root: Element) -> Option<Self> {
        let h1 = root.one(Self::TITLE)?;
        let title = h1.own_text(&["code"]);
        let (kind, rest) = PageKind::split(&title)?;
        let labels = Labels::of(h1);
        let mut crumbs: Vec<String> = root
            .select(Self::CRUMBS)
            .into_iter()
            .map(|e| e.text())
            .collect();
        let name = crumbs
            .pop()
            .unwrap_or_else(|| rest.split('<').next().unwrap_or("").trim().to_string());
        if name.is_empty() {
            return None;
        }
        let generics = rest
            .trim()
            .strip_prefix(name.as_str())
            .map(str::trim)
            .filter(|g| g.starts_with('<'))
            .map(str::to_string);
        let id = crumbs
            .iter()
            .chain(std::iter::once(&name))
            .cloned()
            .collect::<Vec<_>>()
            .join(".");
        let (is_abstract, is_const) = (labels.has("Abstract"), labels.has("Const"));
        Some(Self {
            kind,
            name,
            owner: crumbs,
            id,
            generics,
            is_abstract,
            is_const,
            labels,
        })
    }

    /// The owner path joined with dots, or none for a top-level declaration.
    pub(crate) fn parent(&self) -> Option<String> {
        (!self.owner.is_empty()).then(|| self.owner.join("."))
    }
}
