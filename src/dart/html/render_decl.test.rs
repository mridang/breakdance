use super::*;
use crate::dart::html::entries::entry;

#[test]
fn supertypes_are_written_by_role() {
    let mut e = entry("class", "A");
    e.bases = vec!["B".into(), "I".into(), "J".into()];
    e.sig.roles = vec![Role::Extends, Role::Implements, Role::Implements];
    e.labels = vec!["abstract".into(), "mixinClass".into()];
    let o = render_decl(&e);
    assert_eq!(o["extends"], "B");
    assert_eq!(o["implements"][1], "J");
    assert_eq!(o["abstract"], true);
    assert_eq!(o["mixinClass"], true);
    assert!(!o.contains_key("mixins"));
}
