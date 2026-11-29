pub mod object_removed;

use super::rule::Rule;
use object_removed::ObjectRemoved;

type Factory = fn() -> Vec<Box<dyn Rule>>;

fn shared() -> Vec<Box<dyn Rule>> {
    vec![Box::new(ObjectRemoved)]
}

fn php_rules() -> Vec<Box<dyn Rule>> {
    let mut rules = shared();
    rules.extend(crate::php::rules::rules());
    rules
}

fn rust_rules() -> Vec<Box<dyn Rule>> {
    let mut rules = shared();
    rules.extend(crate::rust::rules::rules());
    rules
}

const REGISTRY: &[(&str, Factory)] = &[
    ("dart", crate::dart::rules::rules),
    ("dotnet", crate::dotnet::rules::rules),
    ("go", crate::go::rules::rules),
    ("java", crate::java::rules::rules),
    ("php", php_rules),
    ("python", crate::python::rules::rules),
    ("ruby", crate::ruby::rules::rules),
    ("rust", rust_rules),
    ("swift", crate::swift::rules::rules),
    ("typescript", crate::typescript::rules::rules),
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
