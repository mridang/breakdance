//! Inheritance: an ancestor that goes away is reported at every depth.

use super::*;

/// C extends B, B extends A. Dropping B's extends removes A from C too.
#[test]
fn ancestor_removed_follows_inheritance_through_any_depth() {
    let old = vec![
        class("A"),
        extending(class("B"), "A"),
        extending(class("C"), "B"),
    ];
    let new = vec![class("A"), class("B"), extending(class("C"), "B")];
    let found = messages("TYPE_SUPERTYPE_REMOVED", old, new);
    assert_eq!(
        found,
        vec![
            (
                "B".to_string(),
                "The class B no longer extends or implements A. Code that uses it that way fails."
                    .to_string()
            ),
            (
                "C".to_string(),
                "The class C no longer extends or implements A. Code that uses it that way fails."
                    .to_string()
            ),
        ]
    );
}
