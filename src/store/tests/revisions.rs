use super::*;

#[test]
fn revisions_are_kept_apart() {
    let snap = rust_snapshot();
    let mut store = Store::in_memory().unwrap();
    let a = store.put(&snap, InputFormat::Html, &[]).unwrap();
    let mut smaller = snap.clone();
    smaller.symbols.truncate(1);
    let b = store.put(&smaller, InputFormat::Html, &[]).unwrap();
    assert_eq!(store.snapshot(a).unwrap(), snap);
    assert_eq!(store.snapshot(b).unwrap(), smaller);
    assert_eq!(store.resolve("latest").unwrap(), b);
}
