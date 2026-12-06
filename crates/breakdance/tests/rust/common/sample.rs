//! Shared fixtures and helpers for the Rust adapter and rule tests.

use breakdance::languages::rust::adapt_html;
use breakdance::model::{Snapshot, Symbol};

/// The pages stable `cargo doc --no-deps` writes for the `sample_api` crate
/// (generated from tests/fixtures/rust/sample_api).
pub const PAGES: &[&str] = &[
    include_str!("../../fixtures/rust/samples/html/index.html"),
    include_str!("../../fixtures/rust/samples/html/shapes/index.html"),
    include_str!("../../fixtures/rust/samples/html/shapes/struct.Point.html"),
    include_str!("../../fixtures/rust/samples/html/shapes/enum.Kind.html"),
    include_str!("../../fixtures/rust/samples/html/shapes/struct.Tuple.html"),
    include_str!("../../fixtures/rust/samples/html/trait.Shape.html"),
    include_str!("../../fixtures/rust/samples/html/type.Alias.html"),
    include_str!("../../fixtures/rust/samples/html/constant.MAX.html"),
    include_str!("../../fixtures/rust/samples/html/static.NAME.html"),
    include_str!("../../fixtures/rust/samples/html/union.U.html"),
    include_str!("../../fixtures/rust/samples/html/enum.Repr.html"),
    include_str!("../../fixtures/rust/samples/html/fn.generic.html"),
    include_str!("../../fixtures/rust/samples/html/fn.from_macro.html"),
    include_str!("../../fixtures/rust/samples/html/fn.leaks.html"),
    include_str!("../../fixtures/rust/samples/html/macro.mk!.html"),
];

pub fn sample() -> Snapshot {
    adapt_html(PAGES).unwrap()
}

pub fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing symbol {id}"))
}
