use super::*;

#[test]
fn the_go_fixture_round_trips_exactly() {
    let snap = parse(GO);
    assert_eq!(round_trip(&snap), snap);
}

#[test]
fn the_go_html_fixture_round_trips_exactly() {
    let snap = parse(GO_HTML);
    assert_eq!(round_trip(&snap), snap);
}

#[test]
fn the_python_fixture_round_trips_exactly() {
    let snap = parse(PYTHON);
    assert_eq!(round_trip(&snap), snap);
}

#[test]
fn two_snapshots_in_one_database_read_back_separately() {
    let go = parse(GO);
    let python = parse(PYTHON);
    let mut conn = Connection::open_in_memory().unwrap();
    let go_id = load(&mut conn, &go).unwrap();
    let python_id = load(&mut conn, &python).unwrap();
    assert_ne!(go_id, python_id);
    assert_eq!(snapshot_of(&conn, go_id), go);
    assert_eq!(snapshot_of(&conn, python_id), python);
}

#[test]
fn a_snapshot_id_that_is_not_in_the_database_is_an_error() {
    let mut conn = Connection::open_in_memory().unwrap();
    crate::ir::migrate::migrate(&mut conn).unwrap();
    let err = super::snapshot(&conn, 7).unwrap_err().to_string();
    assert!(err.contains("no snapshot 7"), "{err}");
}
