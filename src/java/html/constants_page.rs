//! The `constant-values.html` page: its summary tables, one row group per constant.

use super::constant_value::ConstantValue;
use super::constants::Constants;
use super::node::Node;

/// The constants page, or any page that carries a constants summary.
#[derive(Clone, Copy)]
pub(crate) struct ConstantsPage<'a>(Node<'a>);

impl<'a> ConstantsPage<'a> {
    const SUMMARY: &'static str = "section.constants-summary";
    const TABLE: &'static str = "div.summary-table";
    const HEADER: &'static str = "table-header";
    const ID: &'static str = "code[id]";

    pub(crate) fn new(node: Node<'a>) -> Self {
        Self(node)
    }

    /// Whether the page carries a constants summary.
    pub(crate) fn is_page(self) -> bool {
        self.0.first(Self::SUMMARY).is_some()
    }

    /// Adds every constant of the page's tables. A row is three cells: the declaration (with the
    /// id in a `code` element), its type and its value.
    pub(crate) fn read_into(self, out: &mut Constants) {
        for table in self.0.all(Self::TABLE) {
            let cells: Vec<Node<'a>> = table
                .children()
                .into_iter()
                .filter(|c| !c.has_class(Self::HEADER))
                .collect();
            for row in cells.chunks(3) {
                let [first, _, last] = row else {
                    continue;
                };
                let Some(code) = first.first(Self::ID) else {
                    continue;
                };
                let id = code.attr("id").unwrap_or_default().to_string();
                let ty = first
                    .text()
                    .split(' ')
                    .next_back()
                    .unwrap_or_default()
                    .to_string();
                out.insert(
                    id,
                    ConstantValue {
                        ty,
                        raw: last.text(),
                    },
                );
            }
        }
    }
}
