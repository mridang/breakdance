//! Reads property accessors and their visibility from C# text.

use crate::languages::dotnet::ext;
use crate::languages::dotnet::raw::consts::VIS;
use crate::model::Symbol;

/// Accessor visibility of a property (`get`, `set` or `init`). Missing accessors give `None`;
/// an accessor with no keyword takes the property's visibility.
pub(crate) fn accessors(rest: &str, prop_vis: &str) -> (Option<String>, Option<String>, bool) {
    let Some(open) = rest.find('{') else {
        return (None, None, false);
    };
    let close = rest.rfind('}').unwrap_or(rest.len());
    let mut getter = None;
    let mut setter = None;
    let mut init = false;
    for stmt in rest[open + 1..close].split(';') {
        let toks: Vec<&str> = stmt.split_whitespace().collect();
        let Some(last) = toks.last() else {
            continue;
        };
        let vis = toks
            .iter()
            .find(|t| VIS.contains(t))
            .map_or_else(|| prop_vis.to_string(), |t| t.to_string());
        match *last {
            "get" => getter = Some(vis),
            "set" => setter = Some(vis),
            "init" => {
                setter = Some(vis);
                init = true;
            }
            _ => {}
        }
    }
    (getter, setter, init)
}

/// Records the getter and setter visibility of a property symbol, and whether it is init-only.
pub(crate) fn attach_accessors(s: &mut Symbol, rest: &str, prop_vis: &str) {
    let (getter, setter, init) = accessors(rest, prop_vis);
    ext::set(&mut s.ext, "getter", getter);
    ext::set(&mut s.ext, "setter", setter);
    if init {
        ext::set(&mut s.ext, "init_only", true);
    }
}
