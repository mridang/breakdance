//! The extension constraint rule: a member of a constrained extension needs more of its type.

use super::prelude::*;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::BTreeSet;

/// EXTENSION_CONSTRAINT_ADDED catches a member of a constrained extension whose constraint gets
/// stricter: a conformance that is now a stronger protocol, or a requirement that is new.
///
/// Old: `extension Box where Element: Equatable { func same() }`. New: `extension Box where Element:
/// Hashable { func same() }`. `Box<T>.same()` is no longer callable for a type that is
/// `Equatable` and not `Hashable`.
///
/// It breaks users because the member is offered to fewer types. Exceptions: a constraint that is
/// dropped or that a protocol implies (`Hashable` to `Equatable`) is looser and is not reported,
/// and neither is a member that keeps its constraint. Only a member whose page lists its
/// constraints is compared.
pub struct ExtensionConstraintAdded;

impl Compare for ExtensionConstraintAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "EXTENSION_CONSTRAINT_ADDED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeGenericsChanged],
        message: "public {symbol} is now offered only where the extension constraint holds",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.pair_hits(|pair| {
            let (old, new) = (
                pair.old.extension_constraints(),
                pair.new.extension_constraints(),
            );
            let stricter = new
                .iter()
                .any(|now| !old.iter().any(|was| implies(change, pair.old, was, now)));
            let before = if old.is_empty() {
                "none".to_string()
            } else {
                old.join(" and ")
            };
            stricter.then(|| Hit::at(pair.new).change(before, new.join(" and ")))
        })
    }
}

/// The protocols a protocol of the standard library refines, so that a constraint on the refining
/// one satisfies a constraint on any of these.
const REFINES: &[(&str, &[&str])] = &[
    ("Hashable", &["Equatable"]),
    ("Comparable", &["Equatable"]),
    ("Identifiable", &[]),
    ("Codable", &["Encodable", "Decodable"]),
    ("Collection", &["Sequence"]),
    ("BidirectionalCollection", &["Collection"]),
    ("RandomAccessCollection", &["BidirectionalCollection"]),
    ("MutableCollection", &["Collection"]),
    ("RangeReplaceableCollection", &["Collection"]),
    (
        "Numeric",
        &["AdditiveArithmetic", "ExpressibleByIntegerLiteral"],
    ),
    ("SignedNumeric", &["Numeric"]),
    (
        "BinaryInteger",
        &[
            "Numeric",
            "Hashable",
            "Comparable",
            "CustomStringConvertible",
        ],
    ),
    ("FixedWidthInteger", &["BinaryInteger"]),
    ("SignedInteger", &["BinaryInteger", "SignedNumeric"]),
    ("UnsignedInteger", &["BinaryInteger"]),
    (
        "FloatingPoint",
        &["SignedNumeric", "Comparable", "ExpressibleByIntegerLiteral"],
    ),
    (
        "BinaryFloatingPoint",
        &["FloatingPoint", "ExpressibleByFloatLiteral"],
    ),
    (
        "StringProtocol",
        &["BidirectionalCollection", "Comparable", "Hashable"],
    ),
    ("Error", &["Sendable"]),
];

/// Whether the constraint `was` already guarantees the constraint `now`: the two are the same, or
/// both name the same type and the protocol of `was` refines the protocol of `now`.
fn implies(change: &Change, symbol: &Symbol, was: &str, now: &str) -> bool {
    if was == now {
        return true;
    }
    let (Some((was_subject, was_protocol)), Some((now_subject, now_protocol))) = (
        was.split_once(" conforms to "),
        now.split_once(" conforms to "),
    ) else {
        return false;
    };
    if was_subject != now_subject {
        return false;
    }
    let module = symbol.qualified().split('.').next().unwrap_or("");
    let mut known: BTreeSet<String> = BTreeSet::from([was_protocol.to_string()]);
    let own = change.base().ancestors(&format!("{module}.{was_protocol}"));
    known.extend(
        own.iter()
            .map(|name| name.rsplit('.').next().unwrap_or(name).to_string()),
    );
    loop {
        let more: Vec<String> = known
            .iter()
            .filter_map(|name| REFINES.iter().find(|(n, _)| n == name))
            .flat_map(|(_, parents)| parents.iter().map(|p| p.to_string()))
            .filter(|p| !known.contains(p))
            .collect();
        if more.is_empty() {
            break;
        }
        known.extend(more);
    }
    known.contains(now_protocol)
}
