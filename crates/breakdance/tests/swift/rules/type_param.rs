//! The type parameter rule: a public symbol gains a bound on one of its type parameters.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;
use breakdance::model::TypeParam;

const FETCH: &str = "DemoLib.Client.fetch()";

fn with_type_param(bounds: Vec<breakdance::model::TypeRef>) -> breakdance::model::Snapshot {
    let mut snap = base();
    sym(&mut snap, FETCH).type_params = vec![TypeParam {
        name: "T".into(),
        bounds,
        variance: None,
        default: None,
    }];
    snap
}

#[test]
fn a_new_bound_gives_one_finding_with_the_parameter_and_its_bound() {
    let finding = only(run(
        "GENERIC_CONSTRAINT_ADDED",
        &with_type_param(vec![]),
        &with_type_param(vec![ty("Codable")]),
    ));
    assert_eq!(finding.facts.code, Code::TypeGenericsChanged);
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.name, "fetch");
    assert_eq!(finding.facts.before.as_deref(), Some("(none)"));
    assert_eq!(finding.facts.after.as_deref(), Some("T: Codable"));
}
