//! Constant, parameter-type and result-type rules: changed values, changed parameter types and
//! results.

use super::interfaces::package_page;
use super::*;
use crate::common::html_findings;
use breakdance::ir::rule::Severity;

#[test]
fn a_constant_whose_value_changes_is_flagged() {
    let constant = |value: &str| {
        let mut s = make_symbol("example.com/lib.C", Kind::Constant, Some("example.com/lib"));
        s.value = Some(value.into());
        s
    };
    let old = make_snapshot(vec![constant("1")]);
    let new = make_snapshot(vec![constant("-1")]);
    let findings = run("CONSTANT_VALUE_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public example.com/lib.C changed value: 1 -> -1"
    );
}

#[test]
fn a_parameter_whose_type_changes_is_flagged_by_position() {
    let old = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    let new = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("b", "string")],
        None,
    )]);
    let findings = run("PARAMETER_TYPE_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public example.com/lib.F changed parameter a: int -> string"
    );
}

#[test]
fn a_changed_removed_or_gained_result_type_is_flagged() {
    let old = make_snapshot(vec![make_function("example.com/lib.F", &[], Some("int"))]);
    let changed = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[],
        Some("string"),
    )]);
    let removed = make_snapshot(vec![make_function("example.com/lib.F", &[], None)]);
    assert_eq!(
        run("RETURN_TYPE_CHANGED", &old, &changed)[0].message,
        "public example.com/lib.F changed result type: int -> string"
    );
    assert_eq!(
        run("RETURN_TYPE_CHANGED", &old, &removed)[0].message,
        "public example.com/lib.F changed result type: int -> (none)"
    );
    assert_eq!(
        run("RETURN_TYPE_CHANGED", &removed, &old)[0].message,
        "public example.com/lib.F changed result type: (none) -> int"
    );
}

/// The `Mode` type of `example.com/apidiff_consts` with the constants of its block. Each constant is
/// a spec of one `const` group, as the page prints a type's constants.
fn mode_page(block: &str) -> String {
    package_page(
        "example.com/apidiff_consts",
        &format!(
            r##"<h4 tabindex="-1" id="Mode" data-kind="type"><span>type Mode <a href="#Mode">¶</a></span></h4>
<div class="Documentation-declaration"><pre>type Mode <a href="/builtin#string">string</a></pre></div>
{block}"##
        ),
    )
}

/// A typed constant whose printed value changes is flagged with both values.
#[test]
fn a_typed_constant_whose_printed_value_changes_is_flagged() {
    let block = |value: &str| {
        format!(
            r##"<div class="Documentation-typeConstant"><div class="Documentation-declaration"><pre>const (
<span id="ModeOn" data-kind="constant">	ModeOn <a href="#Mode">Mode</a> = &#34;{value}&#34;
</span>)</pre></div></div>"##
        )
    };
    let findings = html_findings(
        &[&mode_page(&block("on"))],
        &[&mode_page(&block("enabled"))],
    );
    let changed: Vec<&str> = findings
        .iter()
        .filter(|f| f.rule == "CONSTANT_VALUE_CHANGED")
        .map(|f| f.message.as_str())
        .collect();
    assert_eq!(
        changed,
        ["public example.com/apidiff_consts.ModeOn changed value: \"on\" -> \"enabled\""]
    );
}

/// A typed constant that becomes a package variable is an object kind change, which is breaking.
#[test]
fn a_typed_constant_that_becomes_a_variable_is_flagged() {
    let constant = r##"<div class="Documentation-typeConstant"><div class="Documentation-declaration"><pre>const (
<span id="ModeOn" data-kind="constant">	ModeOn <a href="#Mode">Mode</a> = &#34;on&#34;
</span>)</pre></div></div>"##;
    let variable = r##"<div class="Documentation-typeVariable"><div class="Documentation-declaration"><pre><span id="ModeOn" data-kind="variable">var ModeOn <a href="#Mode">Mode</a> = &#34;on&#34;</span></pre></div></div>"##;
    let findings = html_findings(&[&mode_page(constant)], &[&mode_page(variable)]);
    assert!(
        findings.iter().any(|f| f.rule == "OBJECT_KIND_CHANGED"
            && f.severity == Severity::Breaking
            && f.message.ends_with("changed kind: constant -> variable")),
        "{findings:?}"
    );
}

/// Moving `iota` to another name of a constant group changes the value of both names, since each
/// name's value is its index in the group.
#[test]
fn moving_iota_in_a_constant_group_changes_the_values() {
    let block = |first: &str, second: &str| {
        format!(
            r##"<div class="Documentation-typeConstant"><div class="Documentation-declaration"><pre>const (
<span id="{first}" data-kind="constant">	{first} <a href="#Mode">Mode</a> = <a href="/builtin#iota">iota</a>
</span><span id="{second}" data-kind="constant">	{second}
</span>	TierC
)</pre></div></div>"##
        )
    };
    let findings = html_findings(
        &[&mode_page(&block("TierA", "TierB"))],
        &[&mode_page(&block("TierB", "TierA"))],
    );
    let mut changed: Vec<&str> = findings
        .iter()
        .filter(|f| f.rule == "CONSTANT_VALUE_CHANGED")
        .map(|f| f.symbol.as_str())
        .collect();
    changed.sort();
    assert_eq!(
        changed,
        [
            "example.com/apidiff_consts.TierA",
            "example.com/apidiff_consts.TierB"
        ]
    );
}
