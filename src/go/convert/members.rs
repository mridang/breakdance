//! Converts struct fields and methods from a dump into member symbols.

use super::context::{ConvertContext, tparam_names};
use super::signature::fill_signature;
use super::symbol::{base, keep, vis};
use super::type_ref::type_ref;
use crate::go::dump::{FuncSpec, TypeSpec};
use crate::go::text::{recv_tparams, strip_recv};
use crate::model::*;
use serde_json::json;

/// Adds one field symbol for each struct field of the type to the output.
pub fn adapt_fields(cx: &ConvertContext<'_>, tid: &str, t: &TypeSpec, out: &mut Vec<Symbol>) {
    for f in &t.fields {
        let mut fs = base(
            &format!("{tid}.{}", f.name),
            Kind::Field,
            &f.name,
            Some(tid),
            "",
            "",
        );
        fs.visibility = vis(&f.visibility);
        keep(&mut fs, "visibility", &f.visibility);
        fs.ty = Some(type_ref(cx, &f.ty));
        if !f.tag.is_empty() {
            fs.ext.insert("tag".into(), json!(f.tag));
        }
        if f.embedded {
            fs.ext.insert("embedded".into(), json!(true));
        }
        out.push(fs);
    }
}

/// Adds the interface methods and the concrete methods of a type to the output.
pub fn adapt_methods(cx: &ConvertContext<'_>, tid: &str, t: &TypeSpec, out: &mut Vec<Symbol>) {
    let owner_tparams = tparam_names(&t.type_params);
    for m in &t.interface_methods {
        let mut ms = method(cx, tid, m, false, &owner_tparams);
        ms.ext.insert("interfaceMethod".into(), json!(true));
        out.push(ms);
    }
    for m in &t.methods {
        let mut ms = method(cx, tid, m, true, &owner_tparams);
        if strip_recv(&m.recv) != tid {
            ms.ext.insert("promoted".into(), json!(true));
        }
        out.push(ms);
    }
}

fn method(
    cx: &ConvertContext<'_>,
    owner: &str,
    m: &FuncSpec,
    concrete: bool,
    owner_tparams: &[String],
) -> Symbol {
    let mut s = base(
        &format!("{owner}.{}", m.name),
        Kind::Method,
        &m.name,
        Some(owner),
        &m.doc,
        &m.deprecated,
    );
    s.visibility = vis(&m.visibility);
    keep(&mut s, "visibility", &m.visibility);
    keep(&mut s, "recv", &m.recv);
    if concrete {
        s.ext.insert("receiver".into(), json!(m.recv));
        if m.ptr_recv {
            s.modifiers.push("pointer-receiver".into());
            s.ext.insert("ptrRecv".into(), json!(true));
        }
    }
    let names = recv_tparams(&m.recv).unwrap_or_else(|| owner_tparams.to_vec());
    fill_signature(&cx.with_tparams(names), &mut s, &m.sig);
    s
}
