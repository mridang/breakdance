//! Package names: the package of a qualified name and the common package of the top-level types.

use super::super::dump::{JType, Nesting};

pub(crate) fn package_of(qn: &str) -> String {
    qn.split('.')
        .take_while(|s| !s.chars().next().is_some_and(char::is_uppercase))
        .collect::<Vec<_>>()
        .join(".")
}

pub(crate) fn common_package(types: &[JType]) -> String {
    let mut common: Option<Vec<String>> = None;
    for t in types.iter().filter(|t| t.nesting != Nesting::Member) {
        let p: Vec<String> = package_of(&t.qualified_name)
            .split('.')
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();
        common = Some(match common {
            None => p,
            Some(c) => c
                .iter()
                .zip(&p)
                .take_while(|(a, b)| a == b)
                .map(|(a, _)| a.clone())
                .collect(),
        });
    }
    common.unwrap_or_default().join(".")
}
