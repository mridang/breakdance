//! The METHOD_THROWS_REMOVED breakage rule, one of the Java rules over the IR.

use super::method_throws_added::UNCHECKED;
use super::prelude::*;
use crate::ir::rule::{Finding, Rule, SnapshotPair};
use crate::ir::rules::core::throws::thrown_by_symbol;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::BTreeSet;

/// The root of the checked exceptions. Catching it is always legal, so a method that stops
/// declaring it is not reported on its own.
const CHECKED_ROOT: &str = "java.lang.Exception";

/// The JDK checked exceptions a method commonly declares, each with its direct superclass. A
/// snapshot records a supertype only for a type it defines, so the JDK's own hierarchy is written
/// here. A name that is neither listed here nor declared with known ancestors is hard to tell
/// apart from an unchecked one, so it is not reported.
const JDK_PARENTS: &[(&str, &str)] = &[
    ("java.io.IOException", "java.lang.Exception"),
    ("java.io.FileNotFoundException", "java.io.IOException"),
    ("java.io.EOFException", "java.io.IOException"),
    (
        "java.io.UnsupportedEncodingException",
        "java.io.IOException",
    ),
    ("java.net.MalformedURLException", "java.io.IOException"),
    ("java.net.UnknownHostException", "java.io.IOException"),
    ("java.net.URISyntaxException", "java.lang.Exception"),
    ("java.lang.InterruptedException", "java.lang.Exception"),
    (
        "java.lang.CloneNotSupportedException",
        "java.lang.Exception",
    ),
    (
        "java.lang.ReflectiveOperationException",
        "java.lang.Exception",
    ),
    (
        "java.lang.ClassNotFoundException",
        "java.lang.ReflectiveOperationException",
    ),
    ("java.sql.SQLException", "java.lang.Exception"),
    (
        "java.util.concurrent.ExecutionException",
        "java.lang.Exception",
    ),
    (
        "java.util.concurrent.TimeoutException",
        "java.lang.Exception",
    ),
    ("java.text.ParseException", "java.lang.Exception"),
    ("java.util.zip.DataFormatException", "java.lang.Exception"),
];

/// What the rule reports under: its id, severity, category and message template.
const SPEC: RuleSpec = RuleSpec {
    id: "METHOD_THROWS_REMOVED",
    severity: Severity::Breaking,
    category: Category::Removed,
    codes: &[Code::ErrorRemoved],
    message: "{kind} {symbol} {detail}",
};

/// Catches a public method or constructor that no longer declares a checked exception it used to declare.
/// Example: `void write(File f) throws IOException` becomes `void write(File f)`.
/// A caller that catches the exception stops compiling with "exception is never thrown in body of
/// corresponding try statement", so it is breaking.
/// Exceptions: an unchecked exception (a RuntimeException or an Error, or a type that extends one),
/// which callers do not catch by necessity; `java.lang.Exception` itself, which every caller may
/// catch; a removed type that a type the method still declares is related to, as a supertype or a
/// subtype, since a caller's catch still compiles; and a type whose checked status the snapshot and
/// the JDK table cannot show, which is not reported.
pub struct MethodThrowsRemoved;

impl Rule for MethodThrowsRemoved {
    fn id(&self) -> &'static str {
        SPEC.id
    }

    fn severity(&self) -> Severity {
        SPEC.severity
    }

    fn category(&self) -> Category {
        SPEC.category
    }

    fn message(&self) -> &'static str {
        SPEC.message
    }

    fn codes(&self) -> &'static [Code] {
        SPEC.codes
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let before = thrown_by_symbol(conn, pair.old)?;
        let after = thrown_by_symbol(conn, pair.new)?;
        let declared = |name: &str| {
            let mut up = change.base().ancestors(name);
            up.extend(change.head().ancestors(name));
            up
        };
        let hits = change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.old.is_any(&[SymbolKind::Method, SymbolKind::Constructor]))
            .flat_map(|pair| {
                let name = pair.old.qualified();
                let old = before.get(name).map_or(&[][..], Vec::as_slice);
                let new = after.get(name).map_or(&[][..], Vec::as_slice);
                checked_removals(old, new, |exception| supertypes(exception, declared))
                    .into_iter()
                    .map(|exception| {
                        let detail = format!(
                            "no longer throws {exception}, so a caller that catches it stops compiling"
                        );
                        Hit::about(pair.old, detail).before(exception)
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Ok(Hit::distinct(hits)
            .into_iter()
            .map(|hit| hit.placed(&change).into_finding(&SPEC))
            .collect())
    }
}

/// The exception names a declaration drops that a caller may still catch: each name that the new
/// declaration does not list, that is a checked exception other than `java.lang.Exception`, and
/// that no exception the new declaration lists is related to. `ancestors` gives the transitive
/// supertypes of a name, as `supertypes` reports them.
pub(crate) fn checked_removals(
    before: &[String],
    after: &[String],
    ancestors: impl Fn(&str) -> BTreeSet<String>,
) -> Vec<String> {
    before
        .iter()
        .filter(|name| !after.contains(name))
        .filter(|name| {
            let up = ancestors(name);
            let unchecked = UNCHECKED.contains(&name.as_str())
                || up.iter().any(|up| UNCHECKED.contains(&up.as_str()));
            let checked = !unchecked && up.contains(CHECKED_ROOT);
            let related = after
                .iter()
                .any(|kept| up.contains(kept) || ancestors(kept).contains(name.as_str()));
            checked && !related
        })
        .cloned()
        .collect()
}

/// The transitive supertypes of a name: the ones `direct` reports for it and for each of them,
/// with the JDK hierarchy added at every level, so a snapshot type that extends a JDK exception
/// reaches `java.lang.Exception`. A cycle of supertypes ends the walk.
pub(crate) fn supertypes(
    name: &str,
    direct: impl Fn(&str) -> BTreeSet<String>,
) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut frontier = vec![name.to_string()];
    while let Some(next) = frontier.pop() {
        let mut parents = direct(&next);
        parents.extend(jdk_parent(&next).map(str::to_string));
        for parent in parents {
            if found.insert(parent.clone()) {
                frontier.push(parent);
            }
        }
    }
    found
}

/// The direct superclass of a JDK checked exception the table lists.
fn jdk_parent(name: &str) -> Option<&'static str> {
    JDK_PARENTS
        .iter()
        .find(|(exception, _)| *exception == name)
        .map(|(_, parent)| *parent)
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "method_throws_removed.test.rs"]
mod tests;
