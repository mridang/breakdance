//! The class-constraint rule: a public protocol gains or loses `AnyObject`.

use super::prelude::*;

/// PROTOCOL_CLASS_CONSTRAINT_CHANGED catches a public protocol that gains or loses `AnyObject`.
///
/// Old: `protocol Delegate: AnyObject`. New: `protocol Delegate`. Code that relies on the
/// protocol being class-only, such as a `weak` reference, a comparison by identity or a change
/// through a `let`, stops compiling. Old: `protocol Plugin`. New: `protocol Plugin: AnyObject`. Every
/// struct or enum that conforms stops compiling.
///
/// It breaks users in both directions: dropping the constraint breaks the code that used it, and
/// adding it breaks the conforming types that are not classes. Exceptions: a protocol that keeps
/// or never had the constraint is not reported, and a protocol that is not public on both sides is
/// skipped.
pub struct ProtocolClassConstraintChanged;

impl Compare for ProtocolClassConstraintChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROTOCOL_CLASS_CONSTRAINT_CHANGED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        codes: &[Code::ParentAdded, Code::ParentRemoved],
        message: "public {symbol} changed whether it is limited to classes",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.pair_hits(|pair| {
            let is_protocol =
                |s: &crate::ir::rules::core::symbol::Symbol| s.is_kind(SymbolKind::Protocol);
            if !(is_protocol(pair.old) && is_protocol(pair.new)) {
                return None;
            }
            match (pair.old.is_class_bound(), pair.new.is_class_bound()) {
                (false, true) => Some(Hit::at(pair.new).code(Code::ParentAdded).after("AnyObject")),
                (true, false) => Some(
                    Hit::at(pair.new)
                        .code(Code::ParentRemoved)
                        .before("AnyObject"),
                ),
                _ => None,
            }
        })
    }
}
