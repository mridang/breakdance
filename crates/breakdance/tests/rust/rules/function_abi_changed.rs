//! Rule tests for `function_changed_abi`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn removing_an_extern_abi_from_a_function_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::leaks")
        .modifiers
        .push("extern \"C\"".into());
    let new = sample();
    let found = run("FUNCTION_ABI_CHANGED", &old, &new);
    assert_one(
        &found,
        "FUNCTION_ABI_CHANGED",
        "sample_api::leaks",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "abi.changed"),
            ("kind", "function"),
            ("name", "leaks"),
            ("before", "extern \"C\""),
            ("after", "(none)"),
        ],
    );
    assert_eq!(
        found[0].message,
        "The calling convention of the function leaks changed from extern \"C\" to (none). Foreign code that calls it fails."
    );
}

/// Benchmark case `exported_function_changes`: the exported functions of the private module
/// `abi_only` change their ABI (parameter count, return value, unwind, target features). Rustdoc
/// renders no item page for a private module, so both sides are the crate root alone.
#[test]
#[ignore = "IMPOSSIBLE_HTML: the function lives in private module abi_only, never rendered"]
fn exported_functions_in_a_private_module_that_change_abi_are_breaking() {
    let root = crate_root("exported_function_changes");
    let findings = html_findings(&[&root], &[&root]);
    assert!(any_breaking(&findings), "{findings:?}");
}

/// Benchmark case `exported_function_no_longer_variadic`: `no_longer_variadic` is exported from the
/// private module `abi_only` and stops being C-variadic. Rustdoc renders no page for it, so both
/// sides are the crate root alone.
#[test]
#[ignore = "IMPOSSIBLE_HTML: the function lives in private module abi_only, never rendered"]
fn an_exported_function_that_stops_being_variadic_is_breaking() {
    let root = crate_root("exported_function_no_longer_variadic");
    let findings = html_findings(&[&root], &[&root]);
    assert!(any_breaking(&findings), "{findings:?}");
}

/// Benchmark case `exported_function_now_variadic`: `now_variadic` is exported from the private
/// module `abi_only` and becomes C-variadic. Rustdoc renders no page for it, so both sides are the
/// crate root alone.
#[test]
#[ignore = "IMPOSSIBLE_HTML: the function lives in private module abi_only, never rendered"]
fn an_exported_function_that_becomes_variadic_is_breaking() {
    let root = crate_root("exported_function_now_variadic");
    let findings = html_findings(&[&root], &[&root]);
    assert!(any_breaking(&findings), "{findings:?}");
}
