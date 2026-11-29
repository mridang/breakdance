//! Parameters removed from a function, and positional parameters that moved.

use super::load::*;

/// Old parameters that are gone and not swallowed by a `*args` or `**kwargs` in the new one.
pub(super) fn removed(old: &[Param], new: &[Param]) -> Vec<String> {
    let args = has_variadic(new);
    let kwargs = has_keyword_variadic(new);
    old.iter()
        .filter(|o| !new.iter().any(|n| n.name == o.name))
        .filter(|o| !match griffe(o.kind) {
            "keyword_only" => kwargs,
            "positional_only" => args,
            "positional" => args && kwargs,
            _ => false,
        })
        .map(|o| o.name.clone())
        .collect()
}

/// Positional parameters whose index changed.
pub(super) fn moved(old: &[Param], new: &[Param]) -> Vec<String> {
    let positional = |p: &Param| matches!(griffe(p.kind), "positional" | "positional_only");
    let mut out = Vec::new();
    for o in old.iter().filter(|o| positional(o)) {
        for n in new.iter().filter(|n| n.name == o.name && positional(n)) {
            if o.position != n.position {
                out.push(format!(
                    "{}: position {} -> {}",
                    o.name, o.position, n.position
                ));
            }
        }
    }
    out
}
