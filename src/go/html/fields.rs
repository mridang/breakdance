//! Reads struct fields and interface lines from a declaration body.

use super::links::Links;
use super::qualify::qualify;
use super::scan::{ident_prefix, top_space};
use super::signature::parse_sig;
use crate::go::dump::{FieldSpec, FuncSpec, TypeSpec};

pub(crate) fn parse_field(
    line: &str,
    own: &str,
    links: &Links,
    scope: &[String],
    ty: &mut TypeSpec,
) {
    let (line, tag) = match line.find('`') {
        Some(i) => (line[..i].trim(), line[i..].trim().to_string()),
        None => (line.trim(), String::new()),
    };
    let fty = |t: &str| qualify(t, own, links, scope);
    match top_space(line) {
        None => {
            let t = fty(line);
            let bare = t.trim_start_matches('*');
            let bare = bare.split('[').next().unwrap_or(bare);
            let name = bare.rsplit('.').next().unwrap_or(bare).to_string();
            ty.fields.push(FieldSpec {
                name,
                ty: t,
                tag,
                embedded: true,
                visibility: "public".into(),
            });
        }
        Some(_) => {
            let mut names = vec![];
            let mut rest = line;
            while let Some(i) = top_space(rest) {
                let word = &rest[..i];
                names.push(word.trim_end_matches(',').to_string());
                rest = rest[i..].trim_start();
                if !word.ends_with(',') {
                    break;
                }
            }
            for n in names {
                ty.fields.push(FieldSpec {
                    name: n,
                    ty: fty(rest),
                    tag: tag.clone(),
                    embedded: false,
                    visibility: "public".into(),
                });
            }
        }
    }
}

pub(crate) fn parse_iface_line(
    line: &str,
    recv: &str,
    own: &str,
    links: &Links,
    scope: &[String],
    vis: &str,
    ty: &mut TypeSpec,
) {
    let name = ident_prefix(line);
    let rest = &line[name.len()..];
    if !name.is_empty() && rest.starts_with('(') {
        if let Some(sig) = parse_sig(rest, vec![], scope, own, links) {
            ty.interface_methods.push(FuncSpec {
                name: name.to_string(),
                recv: recv.to_string(),
                ptr_recv: false,
                sig,
                deprecated: String::new(),
                doc: String::new(),
                visibility: vis.to_string(),
            });
        }
    } else if !line.contains('|') && !line.starts_with('~') {
        ty.embeds.push(qualify(line, own, links, scope));
    }
}
