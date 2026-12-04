//! The `dart doc` page helper: the element selector. Class and text reads come from the shared
//! HTML base.

use scraper::Selector;

pub(super) fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("static selector")
}
