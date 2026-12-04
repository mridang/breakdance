//! The rows of a table and the cells of each row.

use super::node::Node;

/// The cells of each row of a table, in document order. Each inner list holds the descendants of
/// one row that match `cell_css`; a row with no matching cell gives an empty list.
pub fn rows<'a>(table: Node<'a>, row_css: &str, cell_css: &str) -> Vec<Vec<Node<'a>>> {
    table
        .all(row_css)
        .into_iter()
        .map(|row| row.all(cell_css))
        .collect()
}

#[cfg(test)]
#[path = "table.test.rs"]
mod tests;
