//! The finality rules: a public class or member gains `final`, so it can no longer be subclassed or
//! overridden.

use super::prelude::*;

/// MEMBER_FINAL_ADDED catches a public method or property that gains `final`.
///
/// Old: `open func render()`. New: `final func render()`. A subclass that overrides `render()`
/// stops compiling.
///
/// It breaks users because the member can no longer be overridden. Exceptions: only an `open`
/// member can be overridden outside its module, so a public member that was not `open` is not
/// reported; only methods and properties are compared, and a member that was already `final` is not
/// reported.
pub struct MemberFinalAdded;

impl Compare for MemberFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} became final",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed(|pair| {
            (pair.new.is_method_or_property()
                && pair.old.is_open()
                && pair.gained_modifier("final"))
            .then(|| Hit::at(pair.new).modifier("final"))
        })
    }
}
