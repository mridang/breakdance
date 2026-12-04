//! Attributes written in front of a declaration, as DocFX renders them.

use crate::languages::dotnet::raw::attrs::{AttrArg, RawAttr};
use crate::languages::dotnet::text::brackets::close_index;
use crate::languages::dotnet::text::split::split_args;

/// The `[...]` attribute lists in front of a rendered declaration.
pub(crate) struct LeadingAttrs<'a>(pub(crate) &'a str);

impl LeadingAttrs<'_> {
    /// Every attribute in the leading lists, in order.
    pub(crate) fn read(&self) -> Vec<RawAttr> {
        let mut out = vec![];
        let mut s = self.0.trim_start();
        while s.starts_with('[') {
            let Some(end) = close_index(s, '[', ']') else {
                break;
            };
            for item in split_args(&s[1..end - 1]) {
                out.push(attr_of(&item));
            }
            s = s[end..].trim_start();
        }
        out
    }
}

/// One attribute: its type name as the JSON path spells it, and its arguments as text.
fn attr_of(item: &str) -> RawAttr {
    let item = item.trim();
    let (name, args) = match item.find('(') {
        Some(i) => (
            item[..i].trim(),
            split_args(item[i + 1..].trim_end().trim_end_matches(')')),
        ),
        None => (item, vec![]),
    };
    RawAttr {
        ty: attr_type(name),
        arguments: args
            .iter()
            .map(|a| AttrArg {
                value: attr_value(a),
            })
            .collect(),
    }
}

/// Attribute name as the JSON path spells it (`System.ObsoleteAttribute`), so the existing
/// checks on attribute types apply to the declaration text too.
fn attr_type(name: &str) -> String {
    match name {
        "NullableContext" | "Nullable" | "CompilerGenerated" | "IsReadOnly" => {
            format!("System.Runtime.CompilerServices.{name}Attribute")
        }
        "Obsolete" => "System.ObsoleteAttribute".into(),
        "Flags" => "System.FlagsAttribute".into(),
        "EditorBrowsable" => "System.ComponentModel.EditorBrowsableAttribute".into(),
        "DefaultMember" => "System.Reflection.DefaultMemberAttribute".into(),
        n if n.contains('.') || n.ends_with("Attribute") => n.to_string(),
        n => format!("{n}Attribute"),
    }
}

/// Argument as text: a named argument (`error: true`) gives its value, a string loses its
/// quotes and an enum member its type name.
fn attr_value(a: &str) -> String {
    let v = match a.split_once(':') {
        Some((k, v))
            if !k.trim().is_empty()
                && k.trim().chars().all(|c| c.is_alphanumeric() || c == '_') =>
        {
            v.trim()
        }
        _ => a.trim(),
    };
    if let Some(q) = v.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
        return q.replace("\\\"", "\"");
    }
    match v.rsplit_once('.') {
        Some((_, last)) if !v.contains('"') => last.to_string(),
        _ => v.to_string(),
    }
}
