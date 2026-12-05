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
