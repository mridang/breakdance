//! Unit tests for `target_features`, kept beside the code they check.

use super::*;

/// The features of a function that enables `names`.
fn enabling(names: &[&str]) -> TargetFeatures {
    TargetFeatures(names.iter().map(|name| name.to_string()).collect())
}

#[test]
fn a_feature_that_is_newly_enabled_is_required() {
    assert_eq!(
        TargetFeatures::required_beyond(&enabling(&[]), &enabling(&["avx2"])),
        ["avx2"]
    );
}

#[test]
fn a_feature_already_enabled_is_not_required() {
    assert!(TargetFeatures::required_beyond(&enabling(&["avx2"]), &enabling(&["avx2"])).is_empty());
}

#[test]
fn a_feature_implied_by_an_enabled_one_is_not_required() {
    assert!(TargetFeatures::required_beyond(&enabling(&["avx2"]), &enabling(&["avx"])).is_empty());
}

#[test]
fn a_baseline_feature_is_not_required() {
    assert!(TargetFeatures::required_beyond(&enabling(&[]), &enabling(&["sse2"])).is_empty());
}

#[test]
fn a_feature_that_implies_others_only_covers_what_it_implies() {
    assert_eq!(
        TargetFeatures::required_beyond(&enabling(&["avx"]), &enabling(&["avx2"])),
        ["avx2"]
    );
}
