//! The raw value rule: an enum case keeps its name but its raw value changes.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;

fn with_raw_value(raw: &str) -> breakdance::model::Snapshot {
    let mut snap = with_enum_case();
    sym(&mut snap, FAST).value = Some(raw.into());
    snap
}

#[test]
fn a_changed_raw_value_gives_one_finding_with_both_values() {
    let finding = only(run(
        "CONSTANT_VALUE_CHANGED",
        &with_raw_value("1"),
        &with_raw_value("2"),
    ));
    assert_eq!(finding.facts.code, Code::ValueChanged);
    assert_eq!(finding.facts.kind, "enum_case");
    assert_eq!(finding.facts.name, "fast");
    assert_eq!(finding.facts.before.as_deref(), Some("1"));
    assert_eq!(finding.facts.after.as_deref(), Some("2"));
}
