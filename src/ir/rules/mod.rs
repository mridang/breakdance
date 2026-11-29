pub mod dart;
pub mod dotnet;
pub mod java;
pub mod object_removed;
pub mod php;
pub mod python;
pub mod ruby;
pub mod rust;
pub mod swift;
pub mod typescript;

use super::rule::Rule;
use object_removed::ObjectRemoved;

type Factory = fn() -> Vec<Box<dyn Rule>>;

fn shared() -> Vec<Box<dyn Rule>> {
    vec![Box::new(ObjectRemoved)]
}

fn php_rules() -> Vec<Box<dyn Rule>> {
    let mut rules = shared();
    rules.extend(php::rules());
    rules
}

fn rust_rules() -> Vec<Box<dyn Rule>> {
    let mut rules = shared();
    rules.extend(rust::rules());
    rules
}

const REGISTRY: &[(&str, Factory)] = &[
    ("dart", dart::rules),
    ("dotnet", dotnet::rules),
    ("go", crate::go::rules::rules),
    ("java", java::rules),
    ("php", php_rules),
    ("python", python::rules),
    ("ruby", ruby::rules),
    ("rust", rust_rules),
    ("swift", swift::rules),
    ("typescript", typescript::rules),
];

pub fn for_language(language: &str) -> Option<Vec<Box<dyn Rule>>> {
    REGISTRY
        .iter()
        .find(|(name, _)| *name == language)
        .map(|(_, make)| make())
}

pub fn languages() -> impl Iterator<Item = &'static str> {
    REGISTRY.iter().map(|(name, _)| *name)
}

#[cfg(test)]
mod tests;
