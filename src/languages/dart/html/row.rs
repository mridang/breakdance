//! One member row of a summary: its term (`dt`) and its description (`dd`), with the badges and the
//! summary text the page gives for the member.

use super::node::Node;
use crate::base::html::collapse_whitespace;

/// A summary row: the `dt` that names a member and the `dd` that describes it.
pub(crate) struct Row<'a> {
    pub(crate) dt: Node<'a>,
    pub(crate) dd: Option<Node<'a>>,
}

impl<'a> Row<'a> {
    const NAME: &'static str = ".name";
    const FEATURES: &'static str = ".features";
    const FEATURE: &'static str = ".feature";
    const DEPRECATED: &'static str = ".deprecated";
    pub(super) const SIGNATURE: &'static str = ".signature";
    const FROM_EXTENSION: &'static str = ".from-extension";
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
        let mut v = vec![];
        for row in std::iter::once(self.dt).chain(self.dd) {
            for block in row.select(Self::FEATURES) {
                let spans: Vec<String> =
                    block.select(Self::FEATURE).iter().map(Node::read).collect();
                if spans.is_empty() {
                    v.push(block.read());
                } else {
                    v.extend(spans);
                }
            }
        }
        v
    }

    /// Whether the term or its name is marked deprecated.
    pub(crate) fn is_deprecated(&self) -> bool {
        self.dt.has_class("deprecated") || self.dt.first(Self::DEPRECATED).is_some()
    }

    /// The summary text of the description: its text without the feature badges, the "available on"
    /// line of an extension member and the signature shown under an enum value.
    pub(crate) fn summary(&self) -> Option<String> {
        let dd = self.dd?;
        let mut out = String::new();
        for n in dd.element().children() {
            match n.value() {
                scraper::Node::Text(t) => out.push_str(t),
                scraper::Node::Element(_) => {
                    if let Some(c) = scraper::ElementRef::wrap(n) {
                        let c = Node::wrap(c);
                        let skip = c.has_class(Self::FEATURE_CLASS)
                            || c.has_class("from-extension")
                            || c.first(Self::SIGNATURE).is_some();
                        if !skip {
                            out.push_str(&c.text());
                        }
                    }
                }
                _ => {}
            }
        }
        let out = collapse_whitespace(&out);
        (!out.is_empty()).then_some(out)
    }
}
