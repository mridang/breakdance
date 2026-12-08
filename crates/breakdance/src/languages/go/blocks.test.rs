//! Unit tests for `blocks`, kept beside the code they check.

use super::*;

/// A link to a name is resolved to its qualified name, and a builtin name stays bare, with or
/// without the slash that gopages puts before the `#`.
#[test]
fn a_target_is_the_qualified_name_of_its_href() {
    assert_eq!(
        Block::target("https://pkg.go.dev/testing/#T", ""),
        Some("testing.T".into())
    );
    assert_eq!(
        Block::target("https://pkg.go.dev/builtin/#any", ""),
        Some("any".into())
    );
    assert_eq!(
        Block::target("https://pkg.go.dev/builtin#any", ""),
        Some("any".into())
    );
    assert_eq!(
        Block::target("#Box", "ex.com/m/p"),
        Some("ex.com/m/p.Box".into())
    );
    assert_eq!(Block::target("https://ex.com/readme", ""), None);
}
