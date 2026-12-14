//! Rule tests for `enum_discriminants_undefined`: each case runs the rule on two snapshots and
//! checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_fieldless_enum_that_gains_a_drop_impl_loses_defined_discriminants() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Repr")
        .supertypes
        .push(implements("Drop"));
    let found = run("ENUM_DISCRIMINANTS_UNDEFINED", &old, &new);
    assert_one(
        &found,
        "ENUM_DISCRIMINANTS_UNDEFINED",
        "sample_api::Repr",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "value.removed"),
            ("kind", "enum"),
            ("name", "Repr"),
            ("before", "X = 1, Y = 2"),
        ],
    );
}

#[test]
fn a_fieldless_enum_whose_variant_gains_a_field_loses_defined_discriminants() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::shapes::Kind::B.0",
        "sample_api::Repr::X.0",
        "sample_api::Repr::X",
    );
    let found = run("ENUM_DISCRIMINANTS_UNDEFINED", &old, &new);
    assert_one(
        &found,
        "ENUM_DISCRIMINANTS_UNDEFINED",
        "sample_api::Repr",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "value.removed"),
            ("kind", "enum"),
            ("name", "Repr"),
            ("before", "X = 1, Y = 2"),
        ],
    );
}

#[test]
fn an_enum_whose_discriminants_were_already_undefined_is_not_reported() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Kind")
        .supertypes
        .push(implements("Drop"));
    assert!(run("ENUM_DISCRIMINANTS_UNDEFINED", &old, &new).is_empty());
}

/// Benchmark case `enum_discriminant_loss_combinations`, explicit non-unit discriminant cause: the
/// variant `Explicit() = 2` of a `#[repr(u8)]` enum loses its discriminant. Rustdoc writes no
/// `= N` for it, so the enum page is byte-identical on both sides.
#[test]
#[ignore = "IMPOSSIBLE_HTML: rustdoc writes no `= N` for an explicit discriminant"]
fn an_explicit_discriminant_that_is_lost_is_breaking() {
    let page = rd_page(
        "enum",
        "Explicit",
        r#"<div class="main-heading"><h1>Enum <span class="enum">Explicit</span></h1></div>
<pre class="rust item-decl"><code><div class="code-attribute">#[repr(u8)]</div>pub enum Explicit {
    Tuple(),
    Explicit(),
}</code></pre>
<h2 id="variants" class="variants section-header">Variants</h2>
<div class="variants">
<section id="variant.Tuple" class="variant"><h3 class="code-header">Tuple()</h3></section>
<section id="variant.Explicit" class="variant"><h3 class="code-header">Explicit()</h3></section>
</div>"#,
    );
    let root = crate_root("enum_discriminant_loss_combinations");
    let findings = html_findings(&[&root, &page], &[&root, &page]);
    assert!(any_breaking(&findings), "{findings:?}");
}
