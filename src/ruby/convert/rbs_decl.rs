//! Merges one RBS declaration: a constant, a type alias, an interface, or a class or module with
//! its members.

use super::merge::Merge;
use super::namespace::ns_symbol;
use super::rbs_namespace::rbs_namespace;
use crate::model::{Kind, Symbol, Visibility};
use crate::ruby::dump::RDecl;
use crate::ruby::text::strip_abs;
use serde_json::json;

/// Merges one RBS declaration, `d`, into the symbols of the merge.
pub(crate) fn rbs_decl<'a>(m: &mut Merge<'a>, d: &'a RDecl) {
    let id = strip_abs(d.name.as_deref().unwrap()).to_string();
    match d.kind.as_deref() {
        Some("constant") => rbs_constant(m, &id, d),
        Some("type_alias") => rbs_type_alias(m, &id, d),
        Some("interface") => {
            let s = ns_symbol(&mut m.syms, &id, Kind::Interface);
            s.ext.insert("rbs_kind".into(), json!("interface"));
        }
        Some("class" | "module") => rbs_namespace(m, &id, d),
        _ => {}
    }
}

/// Adds the RBS type of a constant to its symbol, creating the symbol when YARD did not.
fn rbs_constant(m: &mut Merge<'_>, id: &str, d: &RDecl) {
    let owner = id.rsplit_once("::").map_or("", |x| x.0).to_string();
    let name = id.rsplit("::").next().unwrap().to_string();
    let s = m.syms.entry(id.to_string()).or_insert_with(|| {
        let mut s = Symbol::new(id, Kind::Constant, &name);
        s.visibility = Visibility::Public;
        s
    });
    if let Some(t) = &d.ty {
        s.ty = Some(m.ctx.ty(t, &owner));
        s.ext.insert("rbs_type".into(), json!(t));
    }
    s.ext.insert("rbs_kind".into(), json!("constant"));
}

/// Adds a type alias symbol with its RBS type.
fn rbs_type_alias(m: &mut Merge<'_>, id: &str, d: &RDecl) {
    let owner = id.rsplit_once("::").map_or("", |x| x.0).to_string();
    let name = id.rsplit("::").next().unwrap().to_string();
    let mut s = Symbol::new(id, Kind::TypeAlias, &name);
    s.visibility = Visibility::Public;
    s.ty = d.ty.as_deref().map(|t| m.ctx.ty(t, &owner));
    if let Some(t) = &d.ty {
        s.ext.insert("rbs_type".into(), json!(t));
    }
    s.ext.insert("rbs_kind".into(), json!("type_alias"));
    m.syms.insert(id.to_string(), s);
}
