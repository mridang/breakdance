//! The visibility rule: a public symbol drops `open`, so it can no longer be overridden outside the
//! module.

use super::prelude::*;

/// OBJECT_VISIBILITY_NARROWED catches a public symbol that drops `open` and stays public.
///
/// Old: `open class Engine`. New: `public class Engine`. A subclass of `Engine` in another module
/// stops compiling.
///
/// It breaks users because clients outside the module can no longer subclass or override the
/// symbol. Exceptions: dropping `open` to `internal` or lower is a removal, so
/// OBJECT_DECLARATION_REMOVED reports it instead.
pub struct ObjectVisibilityNarrowed;

impl Compare for ObjectVisibilityNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_VISIBILITY_NARROWED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        codes: &[Code::AccessReduced],
        message: "public {kind} {symbol} narrowed from open to public",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed(|pair| {
            pair.lost_modifier("open")
                .then(|| Hit::at(pair.new).change("open", "public"))
        })
    }
}
