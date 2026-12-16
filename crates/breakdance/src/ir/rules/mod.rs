pub mod core;
pub mod object_declaration_removed;

use super::rule::Rule;
use object_declaration_removed::ObjectDeclarationRemoved;

type Factory = fn() -> Vec<Box<dyn Rule>>;

fn shared() -> Vec<Box<dyn Rule>> {
    vec![Box::new(ObjectDeclarationRemoved)]
}

fn php_rules() -> Vec<Box<dyn Rule>> {
    let mut rules = shared();
    rules.extend(crate::languages::php::rules::rules());
    rules
}

fn rust_rules() -> Vec<Box<dyn Rule>> {
    let mut rules = shared();
    rules.extend(crate::languages::rust::rules::rules());
    rules
}

const REGISTRY: &[(&str, Factory)] = &[
    ("dart", crate::languages::dart::rules::rules),
    ("dotnet", crate::languages::dotnet::rules::rules),
    ("go", crate::languages::go::rules::rules),
    ("java", crate::languages::java::rules::rules),
    ("php", php_rules),
    ("python", crate::languages::python::rules::rules),
    ("ruby", crate::languages::ruby::rules::rules),
    ("rust", rust_rules),
    ("swift", crate::languages::swift::rules::rules),
    ("typescript", crate::languages::typescript::rules::rules),
];

pub fn for_language(language: &str) -> Option<Vec<Box<dyn Rule>>> {
    REGISTRY
        .iter()
        .find(|(name, _)| *name == language)
        .map(|(_, make)| make())
}

/// The findings of the complete comparison ([`core::unexplained`]) for the language: every API
/// difference that none of the `reported` findings covers and that the language does not count as
/// safe.
pub fn unexplained(
    language: &str,
    conn: &rusqlite::Connection,
    pair: super::rule::SnapshotPair,
    reported: &[super::rule::Finding],
) -> anyhow::Result<Vec<super::rule::Finding>> {
    match language {
        "java" => core::unexplained::findings::<crate::languages::java::rules::coverage::Java>(
            conn, pair, reported,
        ),
        "php" => core::unexplained::findings::<crate::languages::php::rules::coverage::Php>(
            conn, pair, reported,
        ),
        "dotnet" => {
            core::unexplained::findings::<crate::languages::dotnet::rules::coverage::Dotnet>(
                conn, pair, reported,
            )
        }
        "dart" => core::unexplained::findings::<crate::languages::dart::rules::coverage::Dart>(
            conn, pair, reported,
        ),
        "typescript" => core::unexplained::findings::<
            crate::languages::typescript::rules::coverage::TypeScriptCoverage,
        >(conn, pair, reported),
        "python" => {
            core::unexplained::findings::<crate::languages::python::rules::coverage::Python>(
                conn, pair, reported,
            )
        }
        "swift" => core::unexplained::findings::<crate::languages::swift::rules::coverage::Swift>(
            conn, pair, reported,
        ),
        "ruby" => core::unexplained::findings::<crate::languages::ruby::rules::coverage::Ruby>(
            conn, pair, reported,
        ),
        "go" => core::unexplained::findings::<crate::languages::go::rules::coverage::Go>(
            conn, pair, reported,
        ),
        "rust" => core::unexplained::findings::<crate::languages::rust::rules::coverage::Rust>(
            conn, pair, reported,
        ),
        _ => core::unexplained::findings::<core::unexplained::Generic>(conn, pair, reported),
    }
}

/// The findings with each repeat of an earlier one left out, for the languages whose
/// documentation lists a declaration under every path that reaches it: a TypeScript entry point
/// that re-exports a symbol, a subtype that inherits a property, a Rust module that re-exports
/// another crate's. Such a repeat has the same rule, message, name, file, line and side as the
/// first finding, apart from the path of an owner the message names, so it says nothing new. Other languages keep every finding.
pub fn distinct(language: &str, findings: Vec<super::rule::Finding>) -> Vec<super::rule::Finding> {
    if !matches!(language, "typescript" | "rust") {
        return findings;
    }
    let mut seen = std::collections::HashSet::new();
    findings
        .into_iter()
        .filter(|f| {
            // A sentence that names the owner spells it with the path that reached it.
            let message = match f.facts.owner.as_deref() {
                Some(owner) => f
                    .message
                    .replace(owner, owner.rsplit(['.', ':']).next().unwrap_or(owner)),
                None => f.message.clone(),
            };
            let key = format!(
                "{:?}",
                (
                    f.rule,
                    f.severity,
                    &message,
                    &f.facts.name,
                    &f.file,
                    f.line,
                    f.side
                )
            );
            f.file.is_none() || seen.insert(key)
        })
        .collect()
}

/// The id, severity and message of the complete comparison, as `ir rules` lists them.
pub fn unexplained_spec() -> (&'static str, &'static str, &'static str) {
    let spec = core::unexplained::SPEC;
    (spec.id, spec.severity.as_str(), spec.message)
}

/// The pairing key of a language: how two qualified names are the same symbol across two snapshots.
/// PHP reads class, function and method names without case; every other language compares exactly.
pub(crate) fn pairing_key(language: &str) -> core::key::Key {
    match language {
        "php" => crate::languages::php::pairing_key,
        _ => core::key::exact,
    }
}

pub fn languages() -> impl Iterator<Item = &'static str> {
    REGISTRY.iter().map(|(name, _)| *name)
}

#[cfg(test)]
mod tests;
