//! Parameters whose kind, requiredness, default or type changed, and required parameters that were
//! added.

use super::load::*;

/// Parameters whose kind changed in one of Griffe's incompatible directions.
pub(super) fn changed_kind(old: &[Param], new: &[Param]) -> Vec<String> {
    let args = has_variadic(new);
    let kwargs = has_keyword_variadic(new);
    let mut out = Vec::new();
    for o in old {
        for n in new.iter().filter(|n| n.name == o.name) {
            let (ok, nk) = (griffe(o.kind), griffe(n.kind));
            if ok == nk {
                continue;
            }
            let bad = (ok == "positional_only" && nk == "keyword_only")
                || (ok == "keyword_only" && nk == "positional_only")
                || (ok == "positional" && matches!(nk, "positional_only" | "keyword_only"))
                || (nk == "keyword_variadic" && ok != "keyword_only" && !args)
                || (nk == "variadic" && ok != "positional_only" && !kwargs);
            if bad {
                out.push(format!("{}: {ok} -> {nk}", o.name));
            }
        }
    }
    out
}

/// Optional in the old function, required in the new one.
pub(super) fn changed_required(old: &[Param], new: &[Param]) -> Vec<String> {
    old.iter()
        .filter(|o| o.optional)
        .filter(|o| new.iter().any(|n| n.name == o.name && !n.optional))
        .map(|o| o.name.clone())
        .collect()
}

/// Optional in both, neither variadic, with a different default text.
pub(super) fn changed_default(old: &[Param], new: &[Param]) -> Vec<String> {
    let variadic = |p: &Param| matches!(griffe(p.kind), "variadic" | "keyword_variadic");
    let mut out = Vec::new();
    for o in old.iter().filter(|o| o.optional && !variadic(o)) {
        for n in new
            .iter()
            .filter(|n| n.name == o.name && n.optional && !variadic(n))
        {
            if o.default != n.default {
                out.push(format!(
                    "{}: {} -> {}",
                    o.name,
                    o.default.as_deref().unwrap_or(""),
                    n.default.as_deref().unwrap_or("")
                ));
            }
        }
    }
    out
}

/// Annotated in both with different annotation text. Widening to `| None` or `Optional[...]` keeps
/// every value the old annotation accepted, so it is not reported.
pub(super) fn changed_type(old: &[Param], new: &[Param]) -> Vec<String> {
    let mut out = Vec::new();
    for o in old {
        for n in new.iter().filter(|n| n.name == o.name) {
            let (Some(ot), Some(nt)) = (&o.ty, &n.ty) else {
                continue;
            };
            if ot == nt || nt == &format!("{ot} | None") || nt == &format!("Optional[{ot}]") {
                continue;
            }
            out.push(format!("{}: {ot} -> {nt}", o.name));
        }
    }
    out
}

/// Required new parameters whose name did not exist before.
pub(super) fn added_required(old: &[Param], new: &[Param]) -> Vec<String> {
    new.iter()
        .filter(|n| !n.optional)
        .filter(|n| !old.iter().any(|o| o.name == n.name))
        .map(|n| n.name.clone())
        .collect()
}
