//! Builds the id of a member from its owner, name, generic arity, return type and parameter ids.

use crate::languages::dotnet::member::callable::Callable;

/// Builds the member id `Owner#Name`, with the generic arity, the parameter ids and, for the
/// conversion operators, the return type after `->`.
pub(crate) fn member_id(
    owner: &str,
    name: &str,
    arity: usize,
    ret_clr: &Option<String>,
    sig: &Option<Callable>,
) -> String {
    let ret_suffix = match (name, ret_clr) {
        ("op_Implicit" | "op_Explicit", Some(r)) => format!("->{r}"),
        _ => String::new(),
    };
    let arity_suffix = if arity > 0 {
        format!("``{arity}")
    } else {
        String::new()
    };
    let params_part = match sig {
        Some(cs) => format!("({})", cs.ids.join(",")),
        None => String::new(),
    };
    format!("{owner}#{name}{arity_suffix}{params_part}{ret_suffix}")
}
