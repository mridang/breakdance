//! Unit tests for the library root, kept beside the code they check.

/// A panic unwinds to the nearest `catch_unwind`. It aborts the process instead when the test binary
/// is linked with an unwinder that cannot find the frames, so a failing assertion would then end
/// the run with no report.
#[test]
fn a_panic_unwinds_to_catch_unwind() {
    let caught = std::panic::catch_unwind(|| panic!("unwinding"));
    assert!(caught.is_err());
}
