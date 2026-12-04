//! The class hierarchy and the name facts of both snapshots.

use super::scope::Grouped;
use super::side::Side;
use super::type_change::TypeText;
use std::collections::{BTreeMap, BTreeSet};

/// The builtin type names every Dart snapshot knows, even when no snapshot declares them.
const CORE_NAMES: [&str; 16] = [
    "int", "double", "num", "String", "bool", "Null", "Object", "dynamic", "void", "Never", "List",
    "Set", "Map", "Iterable", "Future", "Stream",
];

/// The class hierarchy and the name facts of both snapshots.
pub struct Hier {
    edges: BTreeMap<String, BTreeSet<String>>,
    names: BTreeSet<String>,
    known: BTreeSet<String>,
}

impl Hier {
    /// Collects the declared supertypes, the written type names and the class names of both sides.
    pub fn new(sides: &[&Side]) -> Self {
        let edges = Grouped::by_key(
            sides
                .iter()
                .flat_map(|s| s.declared_edges())
                .collect::<BTreeSet<(String, String)>>(),
        );
        let names = sides
            .iter()
            .flat_map(|s| s.type_texts())
            .map(TypeText::simple_name)
            .collect();
        let known = CORE_NAMES
            .iter()
            .map(|s| s.to_string())
            .chain(sides.iter().flat_map(|s| s.top_level_class_names()))
            .collect();
        Hier {
            edges,
            names,
            known,
        }
    }

    /// True when a class or builtin name is declared or known in either snapshot.
    pub fn knows(&self, name: &str) -> bool {
        self.known.contains(name)
    }

    /// Transitive subtyping: declared supertypes plus the builtin ladder, and every other name
    /// below `Object` and `dynamic`.
    pub fn is_subtype(&self, a: &str, b: &str) -> bool {
        if a != "dynamic" && self.names.contains(a) && (b == "dynamic" || b == "Object") {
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
            .get(a)
            .into_iter()
            .flatten()
            .cloned()
            .chain(builtin.map(str::to_string))
            .collect()
    }
}
