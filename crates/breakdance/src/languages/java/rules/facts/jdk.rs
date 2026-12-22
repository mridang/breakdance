//! The JDK's own type hierarchy for the types an API commonly returns. A page names a JDK type
//! but does not say what it extends, and a snapshot records supertypes only for the types it
//! defines, so the common ones are written here.

use std::collections::BTreeSet;

/// The common JDK types, each with its direct supertypes.
const PARENTS: &[(&str, &[&str])] = &[
    ("java.lang.Integer", &["java.lang.Number"]),
    ("java.lang.Long", &["java.lang.Number"]),
    ("java.lang.Short", &["java.lang.Number"]),
    ("java.lang.Byte", &["java.lang.Number"]),
    ("java.lang.Double", &["java.lang.Number"]),
    ("java.lang.Float", &["java.lang.Number"]),
    ("java.math.BigInteger", &["java.lang.Number"]),
    ("java.math.BigDecimal", &["java.lang.Number"]),
    ("java.lang.Number", &[]),
    ("java.lang.String", &["java.lang.CharSequence"]),
    ("java.lang.StringBuilder", &["java.lang.CharSequence"]),
    ("java.lang.StringBuffer", &["java.lang.CharSequence"]),
    ("java.lang.CharSequence", &[]),
    ("java.util.Collection", &["java.lang.Iterable"]),
    ("java.lang.Iterable", &[]),
    ("java.util.List", &["java.util.Collection"]),
    ("java.util.Set", &["java.util.Collection"]),
    ("java.util.Queue", &["java.util.Collection"]),
    ("java.util.Deque", &["java.util.Queue"]),
    ("java.util.SortedSet", &["java.util.Set"]),
    ("java.util.NavigableSet", &["java.util.SortedSet"]),
    ("java.util.ArrayList", &["java.util.List"]),
    (
        "java.util.LinkedList",
        &["java.util.List", "java.util.Deque"],
    ),
    ("java.util.ArrayDeque", &["java.util.Deque"]),
    ("java.util.HashSet", &["java.util.Set"]),
    ("java.util.LinkedHashSet", &["java.util.HashSet"]),
    ("java.util.TreeSet", &["java.util.NavigableSet"]),
    ("java.util.Map", &[]),
    ("java.util.SortedMap", &["java.util.Map"]),
    ("java.util.NavigableMap", &["java.util.SortedMap"]),
    ("java.util.HashMap", &["java.util.Map"]),
    ("java.util.LinkedHashMap", &["java.util.HashMap"]),
    ("java.util.TreeMap", &["java.util.NavigableMap"]),
];

/// Whether the table lists the type, so its supertypes are known.
pub(crate) fn knows(name: &str) -> bool {
    PARENTS.iter().any(|(known, _)| *known == name)
}

/// The transitive supertypes the table gives a type, and for each of them.
pub(crate) fn supertypes(name: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut frontier = vec![name.to_string()];
    while let Some(next) = frontier.pop() {
        let parents = PARENTS
            .iter()
            .find(|(known, _)| *known == next)
            .map_or(&[][..], |(_, parents)| *parents);
        for parent in parents {
            if found.insert(parent.to_string()) {
                frontier.push(parent.to_string());
            }
        }
    }
    found
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "jdk.test.rs"]
mod tests;
