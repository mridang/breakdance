//! Turns HTML link text and hrefs into CLR uids.

use crate::dotnet::html::parse_type::parse_type;
use crate::dotnet::html::text::capitalize;
use crate::dotnet::html::types::Links;

pub(crate) fn section_kind(id: &str) -> Option<&'static str> {
    Some(match id {
        "constructors" => "constructor",
        "methods" => "method",
        "properties" => "property",
        "fields" => "field",
        "events" => "event",
        "operators" => "operator",
        _ => return None,
    })
}

/// `Name-2` becomes `Name` with arity `` `2 ``.
pub(crate) fn split_arity(s: &str) -> (&str, String) {
    if let Some((base, n)) = s.rsplit_once('-')
        && !n.is_empty()
        && n.chars().all(|c| c.is_ascii_digit())
    {
        return (base, format!("`{n}"));
    }
    (s, String::new())
}

/// Uid of a link target. Pages in the same folder are named after the uid (generic arity
/// `` ` `` becomes `-`), so they are exact. Microsoft Learn links are lower case, so the
/// namespace segments are capitalized and the last segment takes the link text's case.
pub(crate) fn href_uid(href: &str, text: &str) -> Option<String> {
    let href = href.split('#').next().unwrap_or("");
    if let Some(path) = href.strip_prefix("https://learn.microsoft.com/dotnet/api/") {
        let (stem, arity) = split_arity(path);
        let segs: Vec<&str> = stem.split('.').collect();
        let last = segs.last()?;
        let last = if last.eq_ignore_ascii_case(text) {
            text.to_string()
        } else {
            capitalize(last)
        };
        let mut parts: Vec<String> = segs[..segs.len() - 1]
            .iter()
            .map(|s| capitalize(s))
            .collect();
        parts.push(format!("{last}{arity}"));
        return Some(parts.join("."));
    }
    if href.contains("://") {
        return None;
    }
    let stem = href.strip_suffix(".html")?;
    let (stem, arity) = split_arity(stem);
    Some(format!("{stem}{arity}"))
}

pub(crate) fn keyword_uid(k: &str) -> Option<&'static str> {
    Some(match k {
        "bool" => "System.Boolean",
        "byte" => "System.Byte",
        "sbyte" => "System.SByte",
        "char" => "System.Char",
        "decimal" => "System.Decimal",
        "double" => "System.Double",
        "float" => "System.Single",
        "int" => "System.Int32",
        "uint" => "System.UInt32",
        "long" => "System.Int64",
        "ulong" => "System.UInt64",
        "short" => "System.Int16",
        "ushort" => "System.UInt16",
        "nint" => "System.IntPtr",
        "nuint" => "System.UIntPtr",
        "object" | "dynamic" => "System.Object",
        "string" => "System.String",
        "void" => "System.Void",
        _ => return None,
    })
}

/// A C# type as displayed (`Dictionary<string, List<int?>>[]`) in the CLR uid form the
/// JSON path uses (`{}` for type arguments). Nullable markers are dropped here; the caller
/// keeps the displayed text for annotation. Names not resolved by a link stay as written.
pub(crate) fn to_uid(text: &str, links: &Links, scope: &[String]) -> String {
    let chars: Vec<char> = text.chars().filter(|c| *c != '?').collect();
    let mut p = 0;
    parse_type(&chars, &mut p, links, scope)
}
