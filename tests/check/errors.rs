use super::*;

#[test]
fn policy_parse_errors_exit_2_and_name_the_problem() {
    let bad_key = scratch("badkey.toml", "[policy]\nallow_extern = []\n");
    let o = run(&["check", &leakdemo("java"), "--policy", &bad_key]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("allow_extern"), "{}", stderr(&o));
    let bad_toml = scratch("badtoml.toml", "[policy\n");
    assert_eq!(
        run(&["check", &leakdemo("java"), "--policy", &bad_toml])
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn usage_and_io_errors_exit_2() {
    assert_eq!(run(&[]).status.code(), Some(2));
    assert_eq!(run(&["check"]).status.code(), Some(2));
    assert_eq!(
        run(&["check", "/nonexistent/snapshot.json"]).status.code(),
        Some(2)
    );
    assert_eq!(
        run(&["check", &leakdemo("java"), "--format", "xml"])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(
        run(&["check", &leakdemo("java"), "--policy", "/nonexistent.toml"])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(
        run(&["check", &leakdemo("java"), "--bogus"]).status.code(),
        Some(2)
    );
    let garbage = scratch("garbage.json", "{}");
    assert_eq!(run(&["check", &garbage]).status.code(), Some(2));
}
