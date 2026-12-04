//! Where a referenced USR lives: the Swift standard library, the package, or another module.

use crate::model::Origin;
use std::collections::BTreeSet;

/// Origin of a referenced USR. `own` is the package: every module analysed in this run, that
/// is each graph's `module.name` (the module graph plus its extension graphs). A type from a
/// module in `own` is `Internal` even when its declaration is not in the input (the caller
/// leaves `target` empty then). Any other named module is `External`, and the Swift standard
/// library (`Swift`, or USRs with no module prefix) is `Builtin`.
pub(crate) fn classify(usr: &str, own: &BTreeSet<String>) -> Origin {
    let Some(rest) = usr.strip_prefix("s:").or_else(|| usr.strip_prefix("c:")) else {
        return Origin::Unknown;
    };
    if usr.starts_with("c:") {
        return Origin::External;
    }
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return Origin::Builtin;
    }
    let n: usize = digits.parse().unwrap_or(0);
    let module = rest[digits.len()..].chars().take(n).collect::<String>();
    if module == "Swift" {
        Origin::Builtin
    } else if own.contains(&module) {
        Origin::Internal
    } else {
        Origin::External
    }
}

/// Best-effort name from a simple USR such as `s:18TestcontainersCore18WaitStrategyTargetP`:
/// length-prefixed identifiers joined by dots. Needs at least two identifiers to produce a name.
pub(crate) fn demangle(usr: &str) -> Option<String> {
    let mut rest = usr.strip_prefix("s:")?;
    let mut parts = Vec::new();
    loop {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if digits.is_empty() {
            break;
        }
        let n: usize = digits.parse().ok()?;
        let body = rest.get(digits.len()..digits.len() + n)?;
        parts.push(body.to_string());
        rest = &rest[digits.len() + n..];
    }
    if parts.len() < 2 {
        None
    } else {
        Some(parts.join("."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_follows_the_analysed_module_set() {
        let own: BTreeSet<String> = ["Mine", "Sibling"].iter().map(|m| m.to_string()).collect();
        assert_eq!(classify("s:4Mine3FooV", &own), Origin::Internal);
        assert_eq!(classify("s:7Sibling3BarV", &own), Origin::Internal);
        assert_eq!(classify("s:3Dep7HeadersV", &own), Origin::External);
        assert_eq!(classify("s:5Swift6StringV", &own), Origin::Builtin);
        assert_eq!(classify("s:SS", &own), Origin::Builtin);
        assert_eq!(classify("c:objc(cs)NSObject", &own), Origin::External);
    }
}
