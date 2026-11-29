use super::*;
use crate::model::Snapshot;

#[test]
fn every_snapshot_round_trips_through_the_rows() {
    let mut checked = 0;
    for p in snapshot_files() {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(snap) = serde_json::from_str::<Snapshot>(&text) else {
            continue;
        };
        let mut store = Store::in_memory().unwrap();
        let raw = RawInput {
            name: "x.json".into(),
            bytes: text.into_bytes(),
        };
        let id = store.put(&snap, InputFormat::Json, &[raw]).unwrap();
        assert_eq!(store.snapshot(id).unwrap(), snap, "{}", p.display());
        checked += 1;
    }
    assert!(checked >= 10, "only {checked} snapshots checked");
}

#[test]
fn raw_inputs_come_back_byte_equal_and_split_again() {
    let snap = crate::adapters::adapt(
        "java",
        include_str!("../../../tests/fixtures/java/samples/leakdemo.json"),
    )
    .unwrap();
    let inputs = vec![
        RawInput {
            name: "a.json".into(),
            bytes: vec![0, 159, 146, 150],
        },
        RawInput {
            name: "b.json".into(),
            bytes: b"{}".to_vec(),
        },
    ];
    let mut store = Store::in_memory().unwrap();
    let id = store.put(&snap, InputFormat::Json, &inputs).unwrap();
    let rev = store.revision(id).unwrap();
    assert_eq!(rev.inputs, inputs);
    assert_eq!(rev.sha256.len(), 64);
    assert_eq!(store.resolve("latest").unwrap(), id);
    assert!(store.resolve("99").is_err());
    assert!(store.resolve("nope").is_err());
}
