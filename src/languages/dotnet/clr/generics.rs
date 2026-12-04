//! Reads where clauses, type variance and enum underlying types from C# text.

use crate::languages::dotnet::text::brackets::close_index;
use crate::languages::dotnet::text::split::split_args;

/// `where T : a, b where U : c` clauses, as (parameter name, constraints).
pub(crate) fn where_clauses(rest: &str) -> Vec<(String, Vec<String>)> {
    let Some(i) = rest.find("where ") else {
        return vec![];
    };
    rest[i + 6..]
        .split(" where ")
        .filter_map(|clause| {
            let (name, bounds) = clause.split_once(':')?;
            let bounds = split_args(bounds)
                .into_iter()
                .filter(|b| !b.is_empty())
                .collect();
            Some((name.trim().to_string(), bounds))
        })
        .collect()
}

/// The `<...>` that directly follows a type name, with its `in`/`out` variance per parameter.
pub(crate) fn type_variance(rest: &str) -> Vec<Option<String>> {
    let after_kw = rest.split_once(' ').map_or("", |(_, r)| r).trim_start();
    let name_len = after_kw
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(after_kw.len());
    let generics = &after_kw[name_len..];
    if !generics.starts_with('<') {
        return vec![];
    }
    let Some(end) = close_index(generics, '<', '>') else {
        return vec![];
    };
    split_args(&generics[1..end - 1])
        .iter()
        .map(|p| {
            if p.starts_with("in ") {
                Some("in".to_string())
            } else if p.starts_with("out ") {
                Some("out".to_string())
            } else {
                None
            }
        })
        .collect()
}

/// The enum's underlying type from `enum Name : byte`, as a CLR name.
pub(crate) fn enum_underlying(rest: &str) -> String {
    let head = rest.split('{').next().unwrap_or(rest);
    let Some((_, under)) = head.split_once(':') else {
        return "System.Int32".into();
    };
    match under.trim() {
        "byte" => "System.Byte",
        "sbyte" => "System.SByte",
        "short" => "System.Int16",
        "ushort" => "System.UInt16",
        "uint" => "System.UInt32",
        "long" => "System.Int64",
        "ulong" => "System.UInt64",
        _ => "System.Int32",
    }
    .into()
}
