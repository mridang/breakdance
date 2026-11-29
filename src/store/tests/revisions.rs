use super::*;

#[test]
fn revisions_are_kept_apart() {
    let snap = crate::adapters::adapt(
        "java",
        include_str!("../../../tests/fixtures/java/samples/leakdemo.json"),
    )
    .unwrap();
    let mut store = Store::in_memory().unwrap();
    let a = store.put(&snap, InputFormat::Json, &[]).unwrap();
    let mut smaller = snap.clone();
    smaller.symbols.truncate(1);
    let b = store.put(&smaller, InputFormat::Json, &[]).unwrap();
    assert_eq!(store.snapshot(a).unwrap(), snap);
    assert_eq!(store.snapshot(b).unwrap(), smaller);
    assert_eq!(store.resolve("latest").unwrap(), b);
}

#[test]
fn scalar_top_level_keys_become_snapshot_extras() {
    let snap = crate::adapters::adapt(
        "java",
        include_str!("../../../tests/fixtures/java/samples/leakdemo.json"),
    )
    .unwrap();
    let mut store = Store::in_memory().unwrap();
    let id = store.put(&snap, InputFormat::Json, &[]).unwrap();
    assert_eq!(
        store.extras(id).unwrap().len(),
        0,
        "no raw input, no extras"
    );
    let raw = RawInput {
        name: "x.json".into(),
        bytes: br#"{"format":"x/1","n":3,"list":[1],"o":{}}"#.to_vec(),
    };
    let id = store.put(&snap, InputFormat::Json, &[raw]).unwrap();
    let extras = store.extras(id).unwrap();
    assert_eq!(extras.keys().collect::<Vec<_>>(), ["format", "n"]);
    assert_eq!(extras["n"], 3);
}
