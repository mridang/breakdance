//! Parses rendered type text from DocFX HTML into type references.

use crate::dotnet::html::names::keyword_uid;
use crate::dotnet::html::types::Links;

pub(crate) fn skip_ws(c: &[char], p: &mut usize) {
    while c.get(*p).is_some_and(|x| x.is_whitespace()) {
        *p += 1;
    }
}

pub(crate) fn parse_type(c: &[char], p: &mut usize, links: &Links, scope: &[String]) -> String {
    skip_ws(c, p);
    let mut out = if c.get(*p) == Some(&'(') {
        *p += 1;
        let items = parse_list(c, p, ')', links, scope);
        if items.len() == 1 {
            items[0].clone()
        } else {
            format!("System.ValueTuple{{{}}}", items.join(","))
        }
    } else {
        let start = *p;
        while c
            .get(*p)
            .is_some_and(|x| x.is_alphanumeric() || matches!(*x, '_' | '.' | '@'))
        {
            *p += 1;
        }
        let ident: String = c[start..*p].iter().collect();
        if ident.is_empty() {
            return String::new();
        }
        let base = if let Some(k) = keyword_uid(&ident) {
            k.to_string()
        } else if scope.contains(&ident) {
            ident
        } else {
            links.get(&ident).cloned().unwrap_or(ident)
        };
        if c.get(*p) == Some(&'<') {
            *p += 1;
            let args = parse_list(c, p, '>', links, scope);
            let base = if base.contains('`') {
                base
            } else {
                format!("{base}`{}", args.len())
            };
            format!("{base}{{{}}}", args.join(","))
        } else {
            base
        }
    };
    while c.get(*p) == Some(&'[') {
        while let Some(&x) = c.get(*p) {
            *p += 1;
            out.push(x);
            if x == ']' {
                break;
            }
        }
    }
    out
}

pub(crate) fn parse_list(
    c: &[char],
    p: &mut usize,
    close: char,
    links: &Links,
    scope: &[String],
) -> Vec<String> {
    let mut items = vec![];
    loop {
        skip_ws(c, p);
        match c.get(*p) {
            None => break,
            Some(&x) if x == close => {
                *p += 1;
                break;
            }
            Some(&',') => *p += 1,
            Some(_) => {
                let before = *p;
                items.push(parse_type(c, p, links, scope));
                if *p == before {
                    *p += 1;
                }
            }
        }
    }
    items
}
