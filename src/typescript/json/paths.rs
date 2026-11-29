//! Id and path helpers: repo-relative files, callable ids, child paths and unknown-type scanning.

use super::*;

pub(crate) fn known_files(root: &Value) -> Vec<String> {
    let mut v: Vec<String> = root
        .get("symbolIdMap")
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(|m| m.values())
        .filter_map(|e| st(e, "packagePath"))
        .map(String::from)
        .collect();
    if let Some(e) = root
        .get("files")
        .and_then(|f| f.get("entries"))
        .and_then(Value::as_object)
    {
        v.extend(e.values().filter_map(Value::as_str).map(String::from));
    }
    v.retain(|p| !p.is_empty());
    v.sort();
    v.dedup();
    v
}

/// Parameter types joined for ids, e.g. `string,number,...string`.
pub(crate) fn param_key(sig: &Value) -> String {
    list(sig, "parameters")
        .iter()
        .map(|p| {
            let rest = if flag(p, "isRest") { "..." } else { "" };
            let t = p.get("type").map(tt).unwrap_or_else(|| "any".into());
            format!("{rest}{}", t.replace(' ', ""))
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub(crate) fn callable_id(path: &str, sig: &Value) -> String {
    format!("{path}({})", param_key(sig))
}

pub(crate) fn comment_text(parts: &Value) -> String {
    parts
        .as_array()
        .map(|a| a.iter().filter_map(|p| st(p, "text")).collect::<String>())
        .unwrap_or_default()
        .trim()
        .to_string()
}

pub(crate) fn scan_unknown(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(o) => {
            if let Some(Value::String(t)) = o.get("type")
                && !KNOWN_TYPES.contains(&t.as_str())
            {
                out.push(t.clone());
            }
            o.values().for_each(|x| scan_unknown(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| scan_unknown(x, out)),
        _ => {}
    }
}

pub(crate) fn child_path(parent: Option<(&str, u64)>, name: &str, node: &Value) -> String {
    match parent {
        None => name.to_string(),
        Some((p, pk)) => {
            let inst = matches!(pk, CLASS | INTERFACE) && !flag(node, "isStatic");
            format!("{p}{}{name}", if inst { '#' } else { '.' })
        }
    }
}
