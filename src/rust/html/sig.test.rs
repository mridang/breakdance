//! Unit tests for `sig`, kept beside the code they check.

use super::*;

#[test]
fn attributes_round_trip_through_their_text() {
    for t in ["non_exhaustive", "derive(Debug)"] {
        assert_eq!(Attribute::parse(t.into()).text(), t);
    }
}
