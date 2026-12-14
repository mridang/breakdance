//! Rule tests for `trait_newly_sealed`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_trait_gaining_a_sealing_supertrait_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Shape")
        .supertypes
        .push(extends("crate_x::Sealed"));
    let found = run("TRAIT_SEALED_ADDED", &old, &new);
    assert_one(
        &found,
        "TRAIT_SEALED_ADDED",
        "sample_api::Shape",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "modifier.added"),
            ("kind", "trait"),
            ("name", "Shape"),
            ("modifier", "sealed"),
        ],
    );
}

/// Benchmark case `pub_api_sealed_trait_became_unconditionally_sealed`: the `#[doc(hidden)]` module
/// `hidden` holding `Sealed` becomes private, so a consumer that implements `hidden::Sealed` stops
/// compiling. The trait page reads the same on both sides; only its source link moves.
#[test]
#[ignore = "OPEN: the module visibility is not on the item page; a source-page reader is needed"]
fn a_trait_whose_sealing_module_becomes_private_is_breaking() {
    let page = rd_page(
        "trait",
        "HiddenSealedWithWhereSelfBound",
        r#"<div class="main-heading"><h1>Trait <span class="trait"
>HiddenSealedWithWhereSelfBound</span></h1></div>
<pre class="rust item-decl"><code>pub trait HiddenSealedWithWhereSelfBound<div
class="where">where
    Self: Sealed,</div>{ }</code></pre>"#,
    );
    let root = crate_root("pub_api_sealed_trait_became_unconditionally_sealed");
    let findings = html_findings(&[&root, &page], &[&root, &page]);
    assert!(any_breaking(&findings), "{findings:?}");
}
