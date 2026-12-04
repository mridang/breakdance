use super::*;

#[test]
fn rules_lists_object_declaration_removed_for_a_language_with_exit_0() {
    let o = run(&["ir", "rules", "--language", "python"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let out = stdout(&o);
    assert!(
        out.starts_with(
            "OBJECT_DECLARATION_REMOVED\tbreaking\tpublic {kind} {symbol} was removed\n"
        ),
        "{out}"
    );
    assert_eq!(out.lines().count(), 14, "{out}");
}

#[test]
fn rules_for_an_unknown_language_or_without_one_exits_2() {
    let unknown = run(&["ir", "rules", "--language", "cobol"]);
    assert_eq!(code(&unknown), 2);
    assert!(
        stderr(&unknown).contains("expected one of"),
        "{}",
        stderr(&unknown)
    );
    let missing = run(&["ir", "rules"]);
    assert_eq!(code(&missing), 2);
}

#[test]
fn an_unknown_ir_subcommand_prints_usage_and_exits_2() {
    let o = run(&["ir", "frobnicate"]);
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("usage:"), "{}", stderr(&o));
}
