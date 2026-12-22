//! The class hierarchy and the name facts that both snapshots of a change span.

use super::dart_change::DartChange;
use super::type_change::TypeText;
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::SymbolKind;
use std::collections::BTreeSet;

/// The builtin type names every Dart snapshot knows, even when no snapshot declares them.
const CORE_NAMES: [&str; 16] = [
    "int", "double", "num", "String", "bool", "Null", "Object", "dynamic", "void", "Never", "List",
    "Set", "Map", "Iterable", "Future", "Stream",
];

/// The kinds a top-level Dart type can take that other types can name: class, interface, mixin
/// and enum.
const CLASS_LIKE: [SymbolKind; 4] = [
    SymbolKind::Class,
    SymbolKind::Interface,
    SymbolKind::Mixin,
    SymbolKind::Enum,
];

/// The declared `(type, supertype)` edges, the written type names and the class names of both
/// snapshots, all by simple name.
pub(crate) struct Hierarchy {
    edges: BTreeSet<(String, String)>,
    names: BTreeSet<String>,
    known: BTreeSet<String>,
}

impl Hierarchy {
    /// Collects the hierarchy of both sides of the change.
    pub(crate) fn of(change: &Change) -> Self {
        let sides = [change.base(), change.head()];
        let symbols = || sides.iter().flat_map(|side| side.symbols());
        let edges = symbols()
            .flat_map(|s| {
                s.shape()
                    .supertypes()
                    .iter()
                    .map(|(_, text)| (s.name().to_string(), TypeText::simple_name(text)))
            })
            .collect();
        let names = symbols()
            .flat_map(Self::type_texts)
            .map(TypeText::simple_name)
            .collect();
        let known = CORE_NAMES
            .iter()
            .map(|s| s.to_string())
            .chain(sides.iter().flat_map(|side| Self::class_names(side)))
            .collect();
        Hierarchy {
            edges,
            names,
            known,
        }
    }

    /// Every type text the symbol writes: its parameters, return, attribute and supertypes.
    fn type_texts(symbol: &Symbol) -> Vec<&str> {
        symbol
            .params()
            .iter()
            .map(|p| p.written_type())
            .chain(symbol.returns())
            .chain(DartChange::attribute_type(symbol))
            .chain(symbol.shape().supertypes().iter().map(|(_, t)| t.as_str()))
            .collect()
    }

    /// The names of the side's top-level classes, interfaces, mixins and enums. A symbol whose
    /// parent the side does not declare counts as top-level.
    fn class_names(side: &Side) -> Vec<String> {
        side.symbols()
            .iter()
            .filter(|s| CLASS_LIKE.iter().any(|&kind| s.is_kind(kind)))
            .filter(|s| side.parent_of(s).is_none())
            .map(|s| s.name().to_string())
            .collect()
    }

    /// True when a class or builtin name is declared or known in either snapshot.
    pub(crate) fn knows(&self, name: &str) -> bool {
        self.known.contains(name)
    }

    /// Transitive subtyping: declared supertypes plus the builtin ladder, and every other name
    /// below `Object` and `dynamic`.
    pub(crate) fn is_subtype(&self, a: &str, b: &str) -> bool {
        let named = self.names.contains(a) || self.known.contains(a);
        if a != "dynamic" && named && (b == "dynamic" || b == "Object") {
            return true;
        }
        self.reaches(a, b, &BTreeSet::new())
    }

    /// True when `to` is reachable from `from` through supertypes not yet visited.
    fn reaches(&self, from: &str, to: &str, seen: &BTreeSet<String>) -> bool {
        self.direct_supers(from).iter().any(|x| {
            x == to
                || (!seen.contains(x) && {
                    let visited: BTreeSet<String> =
                        seen.iter().cloned().chain([x.clone()]).collect();
                    self.reaches(x, to, &visited)
                })
        })
    }

    /// The declared supertypes of a name, with the builtin `num` above `int` and `double`.
    fn direct_supers(&self, a: &str) -> Vec<String> {
        let builtin = match a {
            "int" | "double" => Some("num"),
            "List" | "Set" => Some("Iterable"),
            _ => None,
        };
        self.edges
            .iter()
            .filter(|(sub, _)| sub == a)
            .map(|(_, sup)| sup.clone())
            .chain(builtin.map(str::to_string))
            .collect()
    }
}
