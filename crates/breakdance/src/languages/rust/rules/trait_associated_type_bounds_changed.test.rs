//! Unit tests for `trait_associated_type_bounds_changed`, kept beside the code they check.

use super::*;

/// The bounds a symbol records, read from the attribute text.
#[test]
fn the_bounds_are_read_from_the_attribute() {
    let read = bounds(Some(r#"["Clone","Send"]"#));
    assert_eq!(written(&read), "Clone + Send");
}

/// An associated type with no recorded bounds has none, and is written as `(none)`.
#[test]
fn no_attribute_means_no_bounds() {
    assert_eq!(written(&bounds(None)), "(none)");
}

/// The same bounds in another order are equal, so a reorder is not a change.
#[test]
fn the_order_of_the_bounds_does_not_matter() {
    assert_eq!(
        bounds(Some(r#"["Clone","Send"]"#)),
        bounds(Some(r#"["Send","Clone"]"#))
    );
}
