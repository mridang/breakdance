use super::text::sha256_hex;
use super::time::rfc3339;

mod revisions;
mod round_trip;

use super::*;

fn snapshot_files() -> Vec<std::path::PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut v: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .flat_map(|lang| {
            std::fs::read_dir(lang.unwrap().path().join("snapshots"))
                .into_iter()
                .flatten()
        })
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    v.sort();
    v
}

/// The pages of the Rust leak demo, as `cargo doc --document-private-items` writes them.
pub(super) const RUST_PAGES: [&str; 5] = [
    include_str!("../../../tests/fixtures/rust/samples/leakdemo-html/index.html"),
    include_str!("../../../tests/fixtures/rust/samples/leakdemo-html/struct.Client.html"),
    include_str!("../../../tests/fixtures/rust/samples/leakdemo-html/struct.Internals.html"),
    include_str!("../../../tests/fixtures/rust/samples/leakdemo-html/struct.Response.html"),
    include_str!("../../../tests/fixtures/rust/samples/leakdemo-html/trait.Transport.html"),
];

pub(super) fn rust_snapshot() -> crate::model::Snapshot {
    crate::adapters::adapt_with("rust", InputFormat::Html, &RUST_PAGES).unwrap()
}

#[test]
fn sha256_matches_known_vectors() {
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn timestamps_are_rfc3339_utc() {
    assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
    assert_eq!(rfc3339(1_709_210_096), "2024-02-29T12:34:56Z");
}
