//! Unit tests for `table`, kept beside the code they check.

use super::*;
use scraper::Html;

/// Reads each row of the first table as the texts of its cells.
fn read(html: &str, row: &str, cell: &str) -> Vec<Vec<String>> {
    let doc = Html::parse_fragment(html);
    let table = Node(doc.root_element()).first("table").expect("a table");
    rows(table, row, cell)
        .iter()
        .map(|cells| cells.iter().map(|c| c.text()).collect())
        .collect()
}

#[test]
fn rows_hold_their_cells_in_order() {
    assert_eq!(
        read(
            "<table><tr><td>a</td><td>b</td></tr><tr><th>c</th></tr></table>",
            "tr",
            "td, th"
        ),
        vec![
            vec!["a".to_string(), "b".to_string()],
            vec!["c".to_string()],
        ]
    );
}

#[test]
fn a_row_with_no_cells_gives_an_empty_list() {
    assert_eq!(
        read("<table><tr></tr></table>", "tr", "td"),
        vec![Vec::<String>::new()]
    );
}

#[test]
fn a_table_with_no_rows_gives_no_rows() {
    assert!(read("<table></table>", "tr", "td").is_empty());
}

#[test]
fn a_selector_that_matches_nothing_gives_no_cells() {
    assert_eq!(
        read("<table><tr><td>a</td></tr></table>", "tr", "span"),
        vec![Vec::<String>::new()]
    );
}
