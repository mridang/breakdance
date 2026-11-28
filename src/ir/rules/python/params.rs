//! The PARAMETER_* breakage kinds: six from Griffe's Parameter*Breakage classes, and
//! PARAMETER_CHANGED_TYPE, which Griffe does not yield. Each reads the parameter lists of a
//! function pair. A detail is the parameter name, or `name: old -> new`.

use super::view::{Comparison, finding};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema::{params_of, type_row};
use crate::ir::vocab::ParamKind;
use anyhow::Result;
use rusqlite::Connection;

/// One parameter of a callable, as the rules read it.
struct Param {
    name: String,
    position: i64,
    kind: Option<ParamKind>,
    optional: bool,
    default: Option<String>,
    /// The annotation text, `None` when the parameter has none.
    ty: Option<String>,
}

/// The parameter list of a symbol, in position order.
fn load(conn: &Connection, symbol_id: i64) -> Result<Vec<Param>> {
    let mut out = Vec::new();
    for p in params_of(conn, symbol_id)? {
        let ty = match p.type_id {
            Some(id) => Some(type_row(conn, id)?.text),
            None => None,
        };
        out.push(Param {
            name: p.name,
            position: p.position,
            kind: p.param_kind,
            optional: p.optional,
            default: p.default_text,
            ty,
        });
    }
    Ok(out)
}

/// Griffe's name for a parameter kind, the words the removed Cozo table read.
fn griffe(kind: Option<ParamKind>) -> &'static str {
    match kind {
        Some(ParamKind::PositionalOnly) => "positional_only",
        Some(ParamKind::PositionalOrKeyword) => "positional",
        Some(ParamKind::KeywordOnly) => "keyword_only",
        Some(ParamKind::VarPositional) => "variadic",
        Some(ParamKind::VarKeyword) => "keyword_variadic",
        None => "",
    }
}

fn has_variadic(params: &[Param]) -> bool {
    params.iter().any(|p| griffe(p.kind) == "variadic")
}

fn has_keyword_variadic(params: &[Param]) -> bool {
    params.iter().any(|p| griffe(p.kind) == "keyword_variadic")
}

/// Old parameters that are gone and not swallowed by a `*args` or `**kwargs` in the new one.
fn removed(old: &[Param], new: &[Param]) -> Vec<String> {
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
fn moved(old: &[Param], new: &[Param]) -> Vec<String> {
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

/// Parameters whose kind changed in one of Griffe's incompatible directions.
fn changed_kind(old: &[Param], new: &[Param]) -> Vec<String> {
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
fn changed_required(old: &[Param], new: &[Param]) -> Vec<String> {
    old.iter()
        .filter(|o| o.optional)
        .filter(|o| new.iter().any(|n| n.name == o.name && !n.optional))
        .map(|o| o.name.clone())
        .collect()
}

/// Optional in both, neither variadic, with a different default text.
fn changed_default(old: &[Param], new: &[Param]) -> Vec<String> {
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
fn changed_type(old: &[Param], new: &[Param]) -> Vec<String> {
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
fn added_required(old: &[Param], new: &[Param]) -> Vec<String> {
    new.iter()
        .filter(|n| !n.optional)
        .filter(|n| !old.iter().any(|o| o.name == n.name))
        .map(|n| n.name.clone())
        .collect()
}

/// Runs one detail function over every function pair and reports each detail as a finding.
fn check_pairs(
    rule: &impl Rule,
    conn: &Connection,
    pair: SnapshotPair,
    detail: fn(&[Param], &[Param]) -> Vec<String>,
) -> Result<Vec<Finding>> {
    let cmp = Comparison::load(conn, pair)?;
    let mut out = Vec::new();
    for p in cmp
        .pairs()
        .into_iter()
        .filter(|p| p.go == "function" && p.gn == "function")
    {
        let old = load(conn, p.old.id)?;
        let new = load(conn, p.new.id)?;
        for d in detail(&old, &new) {
            out.push(finding(rule, p.new, &d));
        }
    }
    Ok(out)
}

macro_rules! parameter_rule {
    ($name:ident, $id:literal, $message:literal, $detail:ident) => {
        pub struct $name;

        impl Rule for $name {
            fn id(&self) -> &'static str {
                $id
            }

            fn severity(&self) -> Severity {
                Severity::Breaking
            }

            fn message(&self) -> &'static str {
                $message
            }

            fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
                check_pairs(self, conn, pair, $detail)
            }
        }
    };
}

parameter_rule!(
    ParameterRemoved,
    "PARAMETER_REMOVED",
    "parameter {detail} was removed from {symbol}",
    removed
);
parameter_rule!(
    ParameterMoved,
    "PARAMETER_MOVED",
    "parameter {detail} of {symbol} moved",
    moved
);
parameter_rule!(
    ParameterChangedKind,
    "PARAMETER_CHANGED_KIND",
    "parameter {detail} of {symbol} changed kind",
    changed_kind
);
parameter_rule!(
    ParameterChangedRequired,
    "PARAMETER_CHANGED_REQUIRED",
    "parameter {detail} of {symbol} became required",
    changed_required
);
parameter_rule!(
    ParameterChangedDefault,
    "PARAMETER_CHANGED_DEFAULT",
    "default of parameter {detail} of {symbol} changed",
    changed_default
);
parameter_rule!(
    ParameterAddedRequired,
    "PARAMETER_ADDED_REQUIRED",
    "required parameter {detail} was added to {symbol}",
    added_required
);
parameter_rule!(
    ParameterChangedType,
    "PARAMETER_CHANGED_TYPE",
    "parameter of {symbol} changed type: {detail}",
    changed_type
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::rules::python::testing::{function, package, param, run, without};
    use crate::model::{Kind, ParamKind as Model};

    fn f(params: Vec<crate::model::Param>) -> crate::model::Symbol {
        function("pkg.f", Kind::Function, "pkg", params, None)
    }

    fn two_positional() -> crate::model::Symbol {
        f(vec![
            param("a", Model::Positional, false, None),
            param("b", Model::Positional, false, None),
        ])
    }

    #[test]
    fn removing_a_parameter_is_one_finding_named_by_it() {
        let old = package(vec![two_positional()]);
        let new = package(vec![f(vec![param("a", Model::Positional, false, None)])]);
        let findings = run(&ParameterRemoved, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].message, "parameter b was removed from pkg.f");
    }

    #[test]
    fn a_removed_keyword_only_parameter_swallowed_by_kwargs_gives_no_finding() {
        let old = package(vec![f(vec![param("k", Model::KeywordOnly, false, None)])]);
        let new = package(vec![f(vec![param(
            "kw",
            Model::KeywordVariadic,
            false,
            None,
        )])]);
        assert!(run(&ParameterRemoved, &old, &new).is_empty());
    }

    #[test]
    fn swapping_positional_parameters_moves_both() {
        let old = package(vec![two_positional()]);
        let new = package(vec![f(vec![
            param("b", Model::Positional, false, None),
            param("a", Model::Positional, false, None),
        ])]);
        let findings = run(&ParameterMoved, &old, &new);
        assert_eq!(findings.len(), 2);
        assert_eq!(
            findings[0].message,
            "parameter a: position 0 -> 1 of pkg.f moved"
        );
    }

    #[test]
    fn a_positional_parameter_that_keeps_its_index_is_not_moved() {
        let old = package(vec![two_positional()]);
        assert!(run(&ParameterMoved, &old, &old).is_empty());
    }

    #[test]
    fn a_positional_only_parameter_made_keyword_only_changes_kind() {
        let old = package(vec![f(vec![param(
            "a",
            Model::PositionalOnly,
            false,
            None,
        )])]);
        let new = package(vec![f(vec![param("a", Model::KeywordOnly, false, None)])]);
        let findings = run(&ParameterChangedKind, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "parameter a: positional_only -> keyword_only of pkg.f changed kind"
        );
    }

    #[test]
    fn unchanged_variadic_parameters_do_not_change_kind() {
        let params = || {
            vec![
                param("args", Model::Variadic, false, None),
                param("kwargs", Model::KeywordVariadic, false, None),
            ]
        };
        let old = package(vec![f(params())]);
        assert!(run(&ParameterChangedKind, &old, &old).is_empty());
    }

    #[test]
    fn an_optional_parameter_that_becomes_required_is_one_finding() {
        let old = package(vec![f(vec![param(
            "a",
            Model::Positional,
            true,
            Some("1"),
        )])]);
        let new = package(vec![f(vec![param("a", Model::Positional, false, None)])]);
        let findings = run(&ParameterChangedRequired, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].message, "parameter a of pkg.f became required");
    }

    #[test]
    fn a_required_parameter_that_stays_required_gives_no_finding() {
        let old = package(vec![f(vec![param("a", Model::Positional, false, None)])]);
        assert!(run(&ParameterChangedRequired, &old, &old).is_empty());
    }

    #[test]
    fn a_changed_default_is_one_finding_with_both_texts() {
        let old = package(vec![f(vec![param(
            "a",
            Model::Positional,
            true,
            Some("1"),
        )])]);
        let new = package(vec![f(vec![param(
            "a",
            Model::Positional,
            true,
            Some("2"),
        )])]);
        let findings = run(&ParameterChangedDefault, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "default of parameter a: 1 -> 2 of pkg.f changed"
        );
    }

    #[test]
    fn an_unchanged_default_gives_no_finding() {
        let old = package(vec![f(vec![param(
            "a",
            Model::Positional,
            true,
            Some("1"),
        )])]);
        assert!(run(&ParameterChangedDefault, &old, &old).is_empty());
    }

    #[test]
    fn a_new_required_parameter_is_one_finding() {
        let old = package(vec![two_positional()]);
        let new = package(vec![f(vec![
            param("a", Model::Positional, false, None),
            param("b", Model::Positional, false, None),
            param("c", Model::Positional, false, None),
        ])]);
        let findings = run(&ParameterAddedRequired, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "required parameter c was added to pkg.f"
        );
    }

    #[test]
    fn a_new_optional_parameter_gives_no_finding() {
        let old = package(vec![two_positional()]);
        let new = package(vec![f(vec![
            param("a", Model::Positional, false, None),
            param("b", Model::Positional, false, None),
            param("c", Model::Positional, true, Some("0")),
        ])]);
        assert!(run(&ParameterAddedRequired, &old, &new).is_empty());
    }

    fn annotated(name: &str, ty: &str) -> crate::model::Param {
        let mut p = param(name, Model::Positional, false, None);
        p.ty = Some(crate::model::TypeRef::text(ty));
        p
    }

    #[test]
    fn a_changed_annotation_is_one_finding_with_both_texts() {
        let old = package(vec![f(vec![annotated("a", "int")])]);
        let new = package(vec![f(vec![annotated("a", "str")])]);
        let findings = run(&ParameterChangedType, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "parameter of pkg.f changed type: a: int -> str"
        );
    }

    #[test]
    fn widening_an_annotation_to_optional_gives_no_finding() {
        let old = package(vec![f(vec![annotated("a", "int")])]);
        let new = package(vec![f(vec![annotated("a", "int | None")])]);
        assert!(run(&ParameterChangedType, &old, &new).is_empty());
    }

    #[test]
    fn a_parameter_without_an_annotation_on_one_side_gives_no_finding() {
        let old = package(vec![two_positional()]);
        let new = package(vec![f(vec![
            annotated("a", "int"),
            param("b", Model::Positional, false, None),
        ])]);
        assert!(run(&ParameterChangedType, &old, &new).is_empty());
    }

    #[test]
    fn a_function_missing_from_the_new_snapshot_is_not_a_pair() {
        let old = package(vec![two_positional()]);
        let new = without(&old, "pkg.f");
        assert!(run(&ParameterRemoved, &old, &new).is_empty());
    }
}
