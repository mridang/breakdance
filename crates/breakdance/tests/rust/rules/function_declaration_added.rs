//! Rule tests for `function_added`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_new_free_function_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::generic",
        "sample_api::added_fn",
        "sample_api",
    );
    let found = run("FUNCTION_DECLARATION_ADDED", &old, &new);
    assert_one(
        &found,
        "FUNCTION_DECLARATION_ADDED",
        "sample_api::added_fn",
        Severity::Review,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.added"),
            ("kind", "function"),
            ("name", "added_fn"),
        ],
    );
}

/// Benchmark case `feature_missing`: the feature `going_missing` is removed, which is breaking for
/// a consumer that enables it. Cargo features do not reach the rustdoc pages, which are identical.
#[test]
#[ignore = "IMPOSSIBLE_HTML: the old and new rustdoc pages are identical"]
fn a_removed_cargo_feature_is_breaking() {
    let root = crate_root("feature_missing");
    let findings = html_findings(&[&root], &[&root]);
    assert!(any_breaking(&findings), "{findings:?}");
}

/// Benchmark case `feature_newly_enables_feature`: `direct_add_root` starts to enable
/// `direct_add_leaf`. Cargo features do not reach the rustdoc pages, which are identical.
#[test]
#[ignore = "IMPOSSIBLE_HTML: the old and new rustdoc pages are identical"]
fn a_feature_that_newly_enables_another_feature_is_breaking() {
    let root = crate_root("feature_newly_enables_feature");
    let findings = html_findings(&[&root], &[&root]);
    assert!(any_breaking(&findings), "{findings:?}");
}

/// Benchmark case `feature_no_longer_enables_feature`: `extras` stops enabling `alloc`. Cargo
/// features do not reach the rustdoc pages, which are identical.
#[test]
#[ignore = "IMPOSSIBLE_HTML: the old and new rustdoc pages are identical"]
fn a_feature_that_no_longer_enables_another_feature_is_breaking() {
    let root = crate_root("feature_no_longer_enables_feature");
    let findings = html_findings(&[&root], &[&root]);
    assert!(any_breaking(&findings), "{findings:?}");
}

/// Benchmark case `feature_not_enabled_by_default`: `becoming_non_default` leaves the default
/// feature list. Cargo features do not reach the rustdoc pages, which are identical.
#[test]
#[ignore = "IMPOSSIBLE_HTML: the old and new rustdoc pages are identical"]
fn a_feature_that_leaves_the_default_features_is_breaking() {
    let root = crate_root("feature_not_enabled_by_default");
    let findings = html_findings(&[&root], &[&root]);
    assert!(any_breaking(&findings), "{findings:?}");
}

/// Benchmark case `features_no_default`: `function_previously_depending_on_A` was behind the
/// feature `A` and is unconditional on the new side. The default build of the old side does not
/// have it, so the new page reads as an added function and the change is not on the page.
#[test]
#[ignore = "IMPOSSIBLE_HTML: the gated item is absent from the default-feature build"]
fn a_feature_gated_function_that_becomes_unconditional_is_breaking() {
    let old = crate_root("features_no_default");
    let new_heading = r#"<div class="main-heading"><h1>Crate <span>features_no_default</span></h1>
</div>"#;
    let new_root = rd_page("mod", "features_no_default", new_heading);
    let new_fn = rd_page(
        "fn",
        "function_previously_depending_on_A",
        r#"<pre class="rust item-decl"><code>pub fn
function_previously_depending_on_A()</code></pre>"#,
    );
    let findings = html_findings(&[&old], &[&new_root, &new_fn]);
    assert!(any_breaking(&findings), "{findings:?}");
}

#[test]
fn a_function_in_a_module_renamed_with_its_old_name_kept_as_an_alias_is_not_new() {
    let findings = compat();
    assert!(
        found(
            &findings,
            "FUNCTION_DECLARATION_ADDED",
            "cx::nb2::newmod::inner"
        )
        .is_empty(),
        "{findings:?}"
    );
}

#[test]
fn a_function_in_a_module_renamed_without_an_alias_is_still_new() {
    let findings = compat();
    assert_eq!(
        found(
            &findings,
            "FUNCTION_DECLARATION_ADDED",
            "cx::nb2::newgone::lost"
        )
        .len(),
        1,
        "{findings:?}"
    );
}
