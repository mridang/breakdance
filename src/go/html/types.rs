//! Reads a named type declaration: its kind, type parameters, fields, methods and underlying type.

use super::body::{body_lines, strip_comment};
use super::fields::{parse_field, parse_iface_line};
use super::links::Links;
use super::qualify::qualify;
use super::scan::{ident_prefix, matching};
use super::signature::type_param_decls;
use crate::go::dump::TypeSpec;

pub(crate) fn parse_type(
    decl: &str,
    doc: &str,
    vis: &str,
    own: &str,
    links: &Links,
) -> Option<TypeSpec> {
    let d = decl.trim().strip_prefix("type ")?.trim_start();
    let name = ident_prefix(d);
    if name.is_empty() {
        return None;
    }
    let mut rest = d[name.len()..].trim_start();
    let mut tps = vec![];
    if rest.starts_with('[')
        && let Some(i) = matching(rest, '[', ']')
        && !rest[1..i].trim().is_empty()
        && !rest[1..i].starts_with(|c: char| c.is_ascii_digit())
    {
        tps = type_param_decls(&rest[1..i], own, links);
        rest = rest[i + 1..].trim_start();
    }
    let scope: Vec<String> = tps.iter().map(|p| p.name.clone()).collect();
    let mut ty = TypeSpec {
        name: name.to_string(),
        kind: String::new(),
        type_params: tps,
        underlying: String::new(),
        alias_of: String::new(),
        fields: vec![],
        embeds: vec![],
        interface_methods: vec![],
        methods: vec![],
        deprecated: String::new(),
        doc: doc.to_string(),
        visibility: vis.to_string(),
    };
    let recv = {
        let names: Vec<&str> = scope.iter().map(String::as_str).collect();
        let args = if names.is_empty() {
            String::new()
        } else {
            format!("[{}]", names.join(", "))
        };
        format!("{own}.{name}{args}")
    };
    if let Some(r) = rest.strip_prefix("= ") {
        ty.kind = "alias".into();
        ty.alias_of = qualify(r, own, links, &scope);
    } else if rest.starts_with("struct") || rest.starts_with("interface") {
        let is_struct = rest.starts_with("struct");
        ty.kind = if is_struct { "struct" } else { "interface" }.into();
        let open = rest.find('{')?;
        let close = open + matching(&rest[open..], '{', '}')?;
        for line in body_lines(&rest[open + 1..close]) {
            let line = strip_comment(&line).to_string();
            if line.is_empty() {
                continue;
            }
            if is_struct {
                parse_field(&line, own, links, &scope, &mut ty);
            } else {
                parse_iface_line(&line, &recv, own, links, &scope, vis, &mut ty);
            }
        }
    } else {
        ty.kind = "defined".into();
        ty.underlying = qualify(rest, own, links, &scope);
    }
    for f in &mut ty.fields {
        f.visibility = vis.to_string();
    }
    Some(ty)
}
