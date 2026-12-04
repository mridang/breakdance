//! The heading of a method or attribute entry: its anchor, the name it gives, its parameter text,
//! its extra words and its aliases.

use super::element::Element;

/// The `h3` heading of one member, `<h3 id="name-instance_method" class="signature">`.
#[derive(Clone, Copy)]
pub(crate) struct Heading<'a>(Element<'a>);

impl<'a> Heading<'a> {
    const NAME: &'static str = "strong";
    const EXTRAS: &'static str = "span.extras";
    const ALIASES: &'static str = ".aliases span[id]";
    const SKIPPED: [&'static str; 4] = ["aliases", "extras", "note", "deprecated"];
    const CLASS_METHOD: &'static str = "-class_method";

    /// Wraps a heading element.
    pub(crate) fn new(heading: Element<'a>) -> Self {
        Self(heading)
    }

    /// The heading's anchor, the id YARD gives it; empty when it has none.
    pub(crate) fn anchor(&self) -> String {
        self.0.attr("id").unwrap_or("").to_string()
    }

    /// True when the anchor names a class method rather than an instance method.
    pub(crate) fn is_class_method(&self) -> bool {
        self.anchor().ends_with(Self::CLASS_METHOD)
    }

    /// The member's name: the text of the heading's `strong`, when there is one.
    pub(crate) fn member_name(&self) -> Option<String> {
        self.0.first(Self::NAME).map(|e| e.text())
    }

    /// What follows the member's name in the heading, such as `(a, b = 1)  ⇒ Type`.
    pub(crate) fn rest(&self, member: &str) -> String {
        self.0
            .text_skipping(&Self::SKIPPED)
            .trim_start_matches(['#', '.'])
            .strip_prefix(member)
            .unwrap_or("")
            .to_string()
    }

    /// The words in the heading's extras, such as `readonly` or `private`.
    pub(crate) fn extras(&self) -> String {
        self.0
            .first(Self::EXTRAS)
            .map(|e| e.text())
            .unwrap_or_default()
    }

    /// The names of the aliases listed under the heading.
    pub(crate) fn aliases(&self) -> Vec<String> {
        self.0.all(Self::ALIASES).iter().map(|e| e.text()).collect()
    }
}
