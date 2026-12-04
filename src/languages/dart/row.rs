//! The summary tables of a dartdoc page: a section lists its members as rows, each a `dt` that
//! names the member and the `dd` that describes it.

use super::docs::raw_text;
use crate::base::html::{Node, collapse_whitespace};
use scraper::ElementRef;
use scraper::node::Node as DomNode;

/// A `section.summary` of a page, with the id that names its member kind.
pub(crate) struct Summary<'a>(Node<'a>);

impl<'a> Summary<'a> {
    /// The summary sections of a page.
    const SECTION: &'static str = "section.summary";
    /// The term of each row.
    const ROW: &'static str = "dt";

    /// Every summary section under the node, in document order.
    pub(crate) fn all(main: Node<'a>) -> Vec<Self> {
        main.all(Self::SECTION).into_iter().map(Self).collect()
    }

    /// The id of the section, which names the kind of its members.
    pub(crate) fn id(&self) -> Option<&'a str> {
        self.0.attr("id")
    }

    /// The rows of the section: each `dt` with the `dd` that follows it.
    pub(crate) fn rows(&self) -> Vec<Row<'a>> {
        self.0
            .all(Self::ROW)
            .into_iter()
            .map(|dt| Row {
                dt,
                dd: next_dd(dt),
            })
            .collect()
    }
}

/// The first `dd` element that follows the node among its siblings, when there is one.
pub(crate) fn next_dd(node: Node<'_>) -> Option<Node<'_>> {
    node.next_siblings()
        .into_iter()
        .find(|sibling| sibling.tag() == "dd")
}

/// A summary row: the `dt` that names a member and the `dd` that describes it.
pub(crate) struct Row<'a> {
    /// The term, which names the member.
    pub(crate) dt: Node<'a>,
    /// The description, when the row has one.
    pub(crate) dd: Option<Node<'a>>,
}

impl<'a> Row<'a> {
    /// The name of the member inside its term.
    const NAME: &'static str = ".name";
    /// The block of feature badges of a term or description.
    const FEATURES: &'static str = ".features";
    /// One feature badge.
    const FEATURE: &'static str = ".feature";
    /// The deprecation marker of a term.
    const DEPRECATED: &'static str = ".deprecated";
    /// The signature of a member.
    pub(super) const SIGNATURE: &'static str = ".signature";
    /// The marker of a member an extension provides.
    const FROM_EXTENSION: &'static str = ".from-extension";
    /// The class of the feature block a summary leaves out.
    const FEATURE_CLASS: &'static str = "features";

    /// The `id` of the term, which names a constructor by its full name.
    pub(crate) fn id(&self) -> &'a str {
        self.dt.attr("id").unwrap_or("")
    }

    /// The node that names the member, when the term has one.
    pub(crate) fn name(&self) -> Option<Node<'a>> {
        self.dt.first(Self::NAME)
    }

    /// Whether the member is inherited, or an extension provides it: such a row belongs to another
    /// declaration.
    pub(crate) fn is_borrowed(&self) -> bool {
        self.dt.has_class("inherited")
            || self.dd.is_some_and(|d| {
                d.has_class("inherited") || d.first(Self::FROM_EXTENSION).is_some()
            })
    }

    /// The feature badges of the row: each `.feature`, or the text of a `.features` block that has
    /// none (dartdoc writes `factory` as `<div class="constructor-modifier features">factory`).
    pub(crate) fn features(&self) -> Vec<String> {
        std::iter::once(self.dt)
            .chain(self.dd)
            .flat_map(|row| row.all(Self::FEATURES))
            .flat_map(|block| {
                let spans: Vec<String> =
                    block.all(Self::FEATURE).iter().map(|f| f.text()).collect();
                if spans.is_empty() {
                    vec![block.text()]
                } else {
                    spans
                }
            })
            .collect()
    }

    /// Whether the term or its name is marked deprecated.
    pub(crate) fn is_deprecated(&self) -> bool {
        self.dt.has_class("deprecated") || self.dt.first(Self::DEPRECATED).is_some()
    }

    /// The summary text of the description: its text without the feature badges, the "available on"
    /// line of an extension member and the signature shown under an enum value.
    pub(crate) fn summary(&self) -> Option<String> {
        let dd = self.dd?;
        let out: String =
            dd.0.children()
                .filter_map(|n| match n.value() {
                    DomNode::Text(t) => {
                        let text: &str = t;
                        Some(text.to_string())
                    }
                    DomNode::Element(_) => ElementRef::wrap(n)
                        .map(Node)
                        .filter(|c| {
                            !(c.has_class(Self::FEATURE_CLASS)
                                || c.has_class("from-extension")
                                || c.first(Self::SIGNATURE).is_some())
                        })
                        .map(raw_text),
                    _ => None,
                })
                .collect();
        let out = collapse_whitespace(&out);
        (!out.is_empty()).then_some(out)
    }
}
