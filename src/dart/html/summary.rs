//! A summary section of a dartdoc page: the table of its members, one row per member.

use super::node::Node;
use super::row::Row;

/// A `section.summary` of a page, with the id that names its member kind.
pub(crate) struct Summary<'a>(Node<'a>);

impl<'a> Summary<'a> {
    const SECTION: &'static str = "section.summary";
    const ROW: &'static str = "dt";

    /// Every summary section under the node, in document order.
    pub(crate) fn all(main: Node<'a>) -> Vec<Self> {
        main.select(Self::SECTION).into_iter().map(Self).collect()
    }

    /// The id of the section, which names the kind of its members.
    pub(crate) fn id(&self) -> Option<&'a str> {
        self.0.attr("id")
    }

    /// The rows of the section: each `dt` with the `dd` that follows it.
    pub(crate) fn rows(&self) -> Vec<Row<'a>> {
        self.0
            .select(Self::ROW)
            .into_iter()
            .map(|dt| Row {
                dt,
                dd: dt.next_sibling_named("dd"),
            })
            .collect()
    }
}
