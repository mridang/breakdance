//! The supertypes a class or interface page lists: its hierarchy diagram and its panels.

use super::element::Element;
use super::super_ref::SuperRef;
use scraper::ElementRef;

/// The hierarchy and the `Extends` and `Implements` panels of one page.
pub(crate) struct Hierarchy<'a>(Element<'a>);

impl<'a> Hierarchy<'a> {
    const TARGETS: &'static str = "section.tsd-hierarchy span.tsd-hierarchy-target";
    const PANELS: &'static str = "section.tsd-panel";
    const PANEL_HEADING: &'static str = "h4";
    const PANEL_ITEMS: &'static str = "ul.tsd-hierarchy > li";

    pub(crate) fn new(root: Element<'a>) -> Self {
        Self(root)
    }

    /// The supertypes of the page named `name`, without duplicates of one relation and text.
    pub(crate) fn supertypes(&self, name: &str) -> Vec<SuperRef> {
        let mut found = vec![];
        for target in self.0.select(Self::TARGETS) {
            if target.text() != name {
                continue;
            }
            let item = target
                .node()
                .parent()
                .and_then(|n| n.parent())
                .and_then(|n| n.parent())
                .and_then(ElementRef::wrap)
                .map(Element::new)
                .filter(|li| li.has_class("tsd-hierarchy-item"));
            if let Some(li) = item {
                found.push(SuperRef::read("extends", li));
            }
        }
        for panel in self.0.select(Self::PANELS) {
            let relation = match panel.one(Self::PANEL_HEADING).map(|e| e.text()).as_deref() {
                Some("Extends") => "extends",
                Some("Implements") => "implements",
                _ => continue,
            };
            for li in panel.select(Self::PANEL_ITEMS) {
                found.push(SuperRef::read(relation, li));
            }
        }
        let mut out: Vec<SuperRef> = vec![];
        for s in found {
            if !out
                .iter()
                .any(|o| o.relation == s.relation && o.text == s.text)
            {
                out.push(s);
            }
        }
        out
    }
}
