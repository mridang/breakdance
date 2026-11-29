//! Reads type parameters and assigns implicit enum values.

use crate::dotnet::clr::generics::where_clauses;
use crate::dotnet::ctx::ctx::Ctx;
use crate::dotnet::ctx::scope::Scope;
use crate::dotnet::raw::node::Syntax;
use crate::model::*;
use serde_json::json;

pub(crate) fn type_params(
    c: &Ctx,
    syntax: Option<&Syntax>,
    rest: &str,
    scope: &Scope,
    variance: &[Option<String>],
) -> Vec<TypeParam> {
    let Some(sy) = syntax else {
        return vec![];
    };
    let clauses = where_clauses(rest);
    sy.type_params
        .iter()
        .enumerate()
        .map(|(i, tp)| {
            let bounds = clauses
                .iter()
                .find(|(n, _)| *n == tp.id)
                .map(|(_, bs)| {
                    bs.iter()
                        .map(|b| {
                            let mut t = c.parse(b, &scope.names());
                            if matches!(
                                b.as_str(),
                                "class" | "struct" | "new()" | "notnull" | "unmanaged" | "default"
                            ) {
                                t.origin = Origin::Builtin;
                            }
                            t
                        })
                        .collect()
                })
                .unwrap_or_default();
            TypeParam {
                name: tp.id.clone(),
                bounds,
                variance: variance.get(i).cloned().flatten(),
                default: None,
            }
        })
        .collect()
}

/// Gives enum members without an explicit value the value C# would give them: the previous
/// value plus one, starting from zero.
pub(crate) fn number_enum_cases(members: &mut [Symbol]) {
    let mut next: Option<i64> = Some(0);
    for m in members.iter_mut().filter(|m| m.kind == Kind::EnumCase) {
        match m.value.as_deref().map(|v| v.parse::<i64>()) {
            Some(Ok(v)) => next = Some(v + 1),
            Some(Err(_)) => next = None,
            None => {
                m.value = next.map(|v| v.to_string());
                m.ext.insert("implicit_value".into(), json!(true));
                next = next.map(|v| v + 1);
            }
        }
    }
}
