//! Reads one declaration's text into dump records: functions and methods, named types with their
//! fields and interface members, and constant or variable blocks.

use super::model::{Context, FieldSpec, FuncSpec, TypeSpec, ValueSpec};
use super::signature::{
    CURLY, Code, PARENS, SQUARE, body_lines, qualify, recv_tparams, signature_spec, strip_comment,
    type_params,
};
use crate::base::html::collapse_whitespace;
use std::iter::once;

/// One interface line: a method, an embedded type, or something that is neither.
enum IfaceLine {
    /// A method the interface declares.
    Method(FuncSpec),
    /// An embedded interface or type, qualified.
    Embed(String),
    /// A union, a tilde term or a method whose signature does not parse.
    Other,
}

/// The function or method a declaration text declares, with its docstring. None when the text is
/// not a function declaration that parses.
pub fn func_spec(text: &str, doc: &str, cx: &Context<'_>) -> Option<FuncSpec> {
    let d = collapse_whitespace(text);
    let rest = d.strip_prefix("func ")?;
    let (recv_raw, rest) = receiver_text(rest)?;
    let name = Code(rest).ident_prefix();
    let tail = &rest[name.len()..];
    let (tps, tail) = if tail.starts_with('[') {
        let i = SQUARE.matching_close(tail, 0)?;
        (type_params(&tail[1..i], cx), &tail[i + 1..])
    } else {
        (vec![], tail)
    };
    let recv_names = recv_raw
        .as_deref()
        .and_then(recv_tparams)
        .unwrap_or_default();
    let scope: Vec<String> = tps
        .iter()
        .map(|p| p.name.clone())
        .chain(recv_names)
        .collect();
    let sig = signature_spec(tail, tps, &scope, cx)?;
    let ptr_recv = recv_raw.as_deref().is_some_and(|r| r.starts_with('*'));
    let recv = match &recv_raw {
        Some(r) => qualify(cx, r, &recv_tparams(r).unwrap_or_default()),
        None => String::new(),
    };
    Some(FuncSpec {
        name: name.to_string(),
        ptr_recv,
        recv,
        sig,
        deprecated: String::new(),
        doc: doc.to_string(),
        visibility: cx.vis.as_str().to_string(),
    })
}

/// Splits off the parenthesised receiver, returning its type text and the rest after it.
fn receiver_text(rest: &str) -> Option<(Option<String>, &str)> {
    if !rest.starts_with('(') {
        return Some((None, rest));
    }
    let i = PARENS.matching_close(rest, 0)?;
    let inner = rest[1..i].trim();
    let ty = match Code(inner).top_space() {
        Some(j) if Code(&inner[..j]).is_ident() => inner[j..].trim(),
        _ => inner,
    };
    Some((Some(ty.to_string()), rest[i + 1..].trim_start()))
}

/// The receiver text of a type's methods: the package, the name and the type parameters in scope.
fn receiver_of(cx: &Context<'_>, name: &str, scope: &[String]) -> String {
    let args = if scope.is_empty() {
        String::new()
    } else {
        format!("[{}]", scope.join(", "))
    };
    format!("{}.{name}{args}", cx.own)
}

/// The named type a declaration text declares, with its docstring. None when the text does not
/// declare a named type that parses.
pub fn type_spec(text: &str, doc: &str, cx: &Context<'_>) -> Option<TypeSpec> {
    let d = text.trim().strip_prefix("type ")?.trim_start();
    let name = Code(d).ident_prefix();
    if name.is_empty() {
        return None;
    }
    let rest = d[name.len()..].trim_start();
    let (tps, rest) = match SQUARE.matching_close(rest, 0) {
        Some(i)
            if rest.starts_with('[')
                && !rest[1..i].trim().is_empty()
                && !rest[1..i].starts_with(|c: char| c.is_ascii_digit()) =>
        {
            (type_params(&rest[1..i], cx), rest[i + 1..].trim_start())
        }
        _ => (vec![], rest),
    };
    let scope: Vec<String> = tps.iter().map(|p| p.name.clone()).collect();
    let base = TypeSpec {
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
        visibility: cx.vis.as_str().to_string(),
    };
    if let Some(r) = rest.strip_prefix("= ") {
        return Some(TypeSpec {
            kind: "alias".into(),
            alias_of: qualify(cx, r, &scope),
            ..base
        });
    }
    if rest.starts_with("struct") || rest.starts_with("interface") {
        return struct_or_interface(rest, base, cx, &scope);
    }
    Some(TypeSpec {
        kind: "defined".into(),
        underlying: qualify(cx, rest, &scope),
        ..base
    })
}

/// Fills a struct or interface type from the text of its body, or none when the body never closes.
fn struct_or_interface(
    rest: &str,
    base: TypeSpec,
    cx: &Context<'_>,
    scope: &[String],
) -> Option<TypeSpec> {
    let is_struct = rest.starts_with("struct");
    let open = rest.find('{')?;
    let close = CURLY.matching_close(rest, open)?;
    let lines: Vec<String> = body_lines(&rest[open + 1..close])
        .iter()
        .map(|l| strip_comment(l).to_string())
        .filter(|l| !l.is_empty())
        .collect();
    if is_struct {
        let fields = lines
            .iter()
            .flat_map(|line| field_specs(line, cx, scope))
            .collect();
        return Some(TypeSpec {
            kind: "struct".into(),
            fields,
            ..base
        });
    }
    let recv = receiver_of(cx, &base.name, scope);
    let items: Vec<IfaceLine> = lines
        .iter()
        .map(|line| iface_line(line, &recv, cx, scope))
        .collect();
    let interface_methods = items
        .iter()
        .filter_map(|item| match item {
            IfaceLine::Method(m) => Some(m.clone()),
            _ => None,
        })
        .collect();
    let embeds = items
        .iter()
        .filter_map(|item| match item {
            IfaceLine::Embed(e) => Some(e.clone()),
            _ => None,
        })
        .collect();
    Some(TypeSpec {
        kind: "interface".into(),
        interface_methods,
        embeds,
        ..base
    })
}

/// Reads one interface line against the receiver it belongs to.
fn iface_line(line: &str, recv: &str, cx: &Context<'_>, scope: &[String]) -> IfaceLine {
    let name = Code(line).ident_prefix();
    let rest = &line[name.len()..];
    if !name.is_empty() && rest.starts_with('(') {
        return match signature_spec(rest, vec![], scope, cx) {
            Some(sig) => IfaceLine::Method(FuncSpec {
                name: name.to_string(),
                recv: recv.to_string(),
                ptr_recv: false,
                sig,
                deprecated: String::new(),
                doc: String::new(),
                visibility: cx.vis.as_str().to_string(),
            }),
            None => IfaceLine::Other,
        };
    }
    if !line.contains('|') && !line.starts_with('~') {
        IfaceLine::Embed(qualify(cx, line, scope))
    } else {
        IfaceLine::Other
    }
}

/// The fields one struct line declares: a group of names sharing a type, one named field, or an
/// embedded type. Every field carries the visibility of the package.
fn field_specs(line: &str, cx: &Context<'_>, scope: &[String]) -> Vec<FieldSpec> {
    let (line, tag) = match line.find('`') {
        Some(i) => (line[..i].trim(), line[i..].trim().to_string()),
        None => (line.trim(), String::new()),
    };
    let visibility = cx.vis.as_str().to_string();
    match Code(line).top_space() {
        None => {
            let ty = qualify(cx, line, scope);
            let bare = ty.trim_start_matches('*');
            let bare = bare.split('[').next().unwrap_or(bare);
            let name = bare.rsplit('.').next().unwrap_or(bare).to_string();
            vec![FieldSpec {
                name,
                ty,
                tag,
                embedded: true,
                visibility,
            }]
        }
        Some(_) => {
            let (names, ty) = field_names(line);
            let ty = qualify(cx, ty, scope);
            names
                .into_iter()
                .map(|name| FieldSpec {
                    name,
                    ty: ty.clone(),
                    tag: tag.clone(),
                    embedded: false,
                    visibility: visibility.clone(),
                })
                .collect()
        }
    }
}

/// The comma-separated field names at the start of a struct line, and the type text after them.
fn field_names(text: &str) -> (Vec<String>, &str) {
    match Code(text).top_space() {
        None => (vec![], text),
        Some(i) => {
            let word = &text[..i];
            let after = text[i..].trim_start();
            let (more, rest) = if word.ends_with(',') {
                field_names(after)
            } else {
                (vec![], after)
            };
            (
                once(word.trim_end_matches(',').to_string())
                    .chain(more)
                    .collect(),
                rest,
            )
        }
    }
}

/// One spec for each name a const or var declaration declares, in order. Other text yields none.
/// A group in parentheses is read one line at a time.
pub fn value_specs(text: &str, doc: &str, cx: &Context<'_>) -> Vec<ValueSpec> {
    let d = text.trim();
    let (kind, rest) = if let Some(r) = d.strip_prefix("const") {
        ("const", r.trim())
    } else if let Some(r) = d.strip_prefix("var") {
        ("var", r.trim())
    } else {
        return vec![];
    };
    let lines: Vec<String> = match rest.strip_prefix('(') {
        Some(group) => body_lines(group.trim_end().trim_end_matches(')')),
        None => vec![rest.to_string()],
    };
    lines
        .iter()
        .map(|line| strip_comment(line))
        .filter(|line| !line.is_empty())
        .flat_map(|line| value_line(line, kind, doc, cx))
        .collect()
}

/// The value specs one line of a const or var declaration declares.
fn value_line(line: &str, kind: &str, doc: &str, cx: &Context<'_>) -> Vec<ValueSpec> {
    let (left, value) = match line.split_once('=') {
        Some((l, v)) => (l.trim(), v.trim()),
        None => (line, ""),
    };
    let (names, rest) = value_names(left);
    let ty = if rest.is_empty() {
        untyped(value).to_string()
    } else {
        qualify(cx, rest, &[])
    };
    names
        .into_iter()
        .map(|name| ValueSpec {
            name,
            kind: kind.into(),
            ty: ty.clone(),
            value: value.to_string(),
            deprecated: String::new(),
            doc: doc.to_string(),
            visibility: cx.vis.as_str().to_string(),
        })
        .collect()
}

/// The comma-separated names at the start of a value line, and the type text after them.
fn value_names(text: &str) -> (Vec<String>, &str) {
    let word = Code(text).ident_prefix();
    if word.is_empty() {
        return (vec![], text);
    }
    let after = text[word.len()..].trim_start();
    match after.strip_prefix(',') {
        Some(r) => {
            let (more, rest) = value_names(r.trim_start());
            (once(word.to_string()).chain(more).collect(), rest)
        }
        None => (vec![word.to_string()], after),
    }
}

/// The untyped kind of a constant value, or empty when the value has no untyped literal form.
fn untyped(value: &str) -> &'static str {
    let v = value.trim().trim_start_matches(['-', '+']).trim_start();
    let number = v.starts_with(|c: char| c.is_ascii_digit()) || v.starts_with(".5");
    if v.starts_with(['"', '`']) {
        "untyped string"
    } else if v.starts_with('\'') {
        "untyped rune"
    } else if v == "true" || v == "false" {
        "untyped bool"
    } else if number && v.contains('.') {
        "untyped float"
    } else if number {
        "untyped int"
    } else {
        ""
    }
}
