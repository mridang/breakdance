//! Rule tests for `type_kind_changed`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_struct_becoming_an_enum_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point").kind = breakdance::model::Kind::Enum;
    let found = run("OBJECT_KIND_CHANGED", &old, &new);
    assert_one(
        &found,
        "OBJECT_KIND_CHANGED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.kind-changed"),
            ("kind", "enum"),
            ("name", "Point"),
            ("before", "struct"),
            ("after", "enum"),
        ],
    );
}

/// Benchmark case `semver_trick_self_referential`: `Example` is defined on the old side and
/// re-exported from a private module on the new side. The single-version probe does not build the
/// dependency graph where the two versions meet, and the page of `Example` reads the same apart
/// from the version string.
#[test]
#[ignore = "OPEN: needs two dependency versions in one graph, which the probe does not build"]
fn a_struct_that_becomes_a_reexport_of_a_private_module_is_breaking() {
    let page = rd_page(
        "struct",
        "Example",
        r#"<div class="main-heading"><h1>Struct <span class="struct">Example</span></h1></div>
<pre class="rust item-decl"><code>pub struct Example;</code></pre>"#,
    );
    let root = crate_root("semver_trick_self_referential");
    let findings = html_findings(&[&root, &page], &[&root, &page]);
    assert!(any_breaking(&findings), "{findings:?}");
}
