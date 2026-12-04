//! The supertype lists of a page: the `Conforms To` and `Inherits From` sections.

use super::element::Element;
use super::supertype::Supertype;
use super::url_key::UrlKey;

/// The relationship sections of one page.
pub(super) struct Relationships<'a> {
    root: Element<'a>,
}

impl<'a> Relationships<'a> {
    const SECTION: &'static str = ".contenttable-section";
    const TITLE: &'static str = "h3.contenttable-title";
    const ITEM: &'static str = "li.relationships-item";
    const LINK: &'static str = "a";

    pub(super) fn new(root: Element<'a>) -> Self {
        Self { root }
    }

    /// The entries of the `Conforms To` and `Inherits From` sections, in page order.
    pub(super) fn supertypes(&self) -> Vec<Supertype> {
        let mut supers = Vec::new();
        for section in self.root.all(Self::SECTION) {
            let Some(title) = section.first(Self::TITLE) else {
                continue;
            };
            let Some(relation) = Self::relation(&title.text()) else {
                continue;
            };
            for item in section.all(Self::ITEM) {
                let link = item
                    .first(Self::LINK)
                    .and_then(|a| a.attr("href"))
                    .and_then(UrlKey::parse);
                supers.push(Supertype {
                    relation,
                    link,
                    text: item.text(),
                });
            }
        }
        supers
    }

    /// The relationship kind a section title names, or `None` for a section that is not one.
    fn relation(title: &str) -> Option<&'static str> {
        match title {
            "Conforms To" => Some("conformsTo"),
            "Inherits From" => Some("inheritsFrom"),
            _ => None,
        }
    }
}
