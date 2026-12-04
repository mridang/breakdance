//! A `div.tsd-description`: the description of one signature, with its comments and aside.

use super::element::Element;
use super::labels::Labels;
use super::sources_aside::SourcesAside;

/// The description block of one signature: its comment blocks, labels, aside and defaults.
pub(crate) struct Description<'a>(Element<'a>);

impl<'a> Description<'a> {
    pub(crate) fn new(block: Element<'a>) -> Self {
        Self(block)
    }

    /// Direct `div.tsd-comment` blocks. TypeDoc puts `@deprecated` in a block of its own, after
    /// the Returns heading, so every block is read.
    pub(crate) fn comments(&self) -> Vec<Element<'a>> {
        self.0
            .children_named("div")
            .into_iter()
            .filter(|c| c.has_class("tsd-comment"))
            .collect()
    }

    /// The label tags directly inside the description.
    pub(crate) fn labels(&self) -> Labels {
        Labels::of(self.0)
    }

    /// The sources aside of the description, when it has one.
    pub(crate) fn aside(&self) -> Option<SourcesAside<'a>> {
        self.0
            .child("aside", Some("tsd-sources"))
            .map(SourcesAside::new)
    }

    /// `name = value` defaults from the signature's parameter list.
    pub(crate) fn param_defaults(&self) -> Vec<(String, String)> {
        let Some(list) = self
            .0
            .child("div", Some("tsd-parameters"))
            .and_then(|d| d.child("ul", Some("tsd-parameter-list")))
        else {
            return vec![];
        };
        list.children_named("li")
            .into_iter()
            .filter_map(|li| {
                let name = li.one("span.tsd-kind-parameter")?.text();
                let text = li.text();
                let (_, default) = text.split_once(" = ")?;
                Some((name, default.trim().to_string()))
            })
            .collect()
    }
}
