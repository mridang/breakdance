//! Merges an RBS class or module: its supertypes, type parameters, and the members that become
//! methods, attributes and aliases.

use super::ext::rbs_member_ext;
use super::merge::{MAcc, Merge, sep};
use super::namespace::ns_symbol;
use super::supertypes::push_unique;
use crate::model::{Kind, TypeParam};
use crate::ruby::dump::RDecl;
use serde_json::json;

/// Merges the RBS class or module `d`, named `id`, into its namespace symbol and pending entries.
pub(crate) fn rbs_namespace<'a>(m: &mut Merge<'a>, id: &str, d: &'a RDecl) {
    let kind = if d.kind.as_deref() == Some("module") {
        Kind::Mixin
    } else {
        Kind::Class
    };
    let s = ns_symbol(&mut m.syms, id, kind);
    if let Some(k) = &d.kind {
        s.ext.insert("rbs_kind".into(), json!(k));
    }
    if let Some(sc) = d.superclass.as_deref() {
        push_unique(&mut s.supertypes, "extends", m.ctx.ty(sc, id));
        s.ext.insert("rbs_superclass".into(), json!(sc));
    }
    for p in &d.type_params {
        if !s.type_params.iter().any(|t| &t.name == p) {
            s.type_params.push(TypeParam {
                name: p.clone(),
                bounds: vec![],
                variance: None,
                default: None,
            });
        }
    }
    if let Some(f) = &d.file {
        s.ext.entry("rbs_file".into()).or_insert(json!(f));
    }
    for mb in &d.members {
        let name = mb.name.clone().unwrap_or_default();
        match mb.member.as_str() {
            "include" | "extend" | "prepend" => {
                rbs_member_ext(&mut s.ext, mb);
                let rel = format!("{}s", mb.member);
                push_unique(&mut s.supertypes, &rel, m.ctx.ty(&name, id));
            }
            "method" => {
                let stat = mb.kind.as_deref() == Some("singleton");
                let key = format!("{id}{}{name}", sep(stat));
                let e = m.macc.entry(key).or_insert(MAcc {
                    owner: id.to_string(),
                    name,
                    stat,
                    yard: None,
                    rbs: vec![],
                });
                e.rbs.push(mb);
            }
            "attrreader" | "attrwriter" | "attraccessor" => {
                let key = format!("{id}#{name}");
                let e = m.aacc.entry(key).or_default();
                e.owner = id.to_string();
                e.name = name;
                e.read |= mb.member != "attrwriter";
                e.write |= mb.member != "attrreader";
                e.rbs.push(mb);
            }
            "alias" => {
                rbs_member_ext(&mut s.ext, mb);
                m.aliases
                    .push((id.to_string(), name, mb.old.clone().unwrap_or_default()));
            }
            _ => {}
        }
    }
}
