//! Counts and determinism of the parsed snapshot.

use super::*;

#[test]
fn counts_and_determinism() {
    let s = snap();
    assert_eq!(s.package, "Zitadel\\Client");
    assert_eq!(s.language, "php");
    let n = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
    assert_eq!(n(Kind::Class), 3);
    assert_eq!(n(Kind::Interface), 3);
    assert_eq!(n(Kind::Enum), 3);
    assert_eq!(n(Kind::EnumCase), 25);
    assert_eq!(s.symbols.len(), 84);
    let ids: Vec<_> = s.symbols.iter().map(|x| x.id.clone()).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(ids, sorted);
    assert_eq!(snap(), s);
    assert!(s.unresolved.iter().any(
        |u| u.symbol.as_deref() == Some("Zitadel\\Client\\ApiClient")
            && u.reason.contains("duplicate")
    ));
}
