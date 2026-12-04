//! The members of one phpDocumentor class-like declaration: methods, properties and constants. A
//! member inherited from another class is skipped, because the declaring class carries it.

use crate::model::*;
use crate::php::convert::ctx::*;
use crate::php::convert::doc_tag::*;
use crate::php::phpdoc::callable::*;
use crate::php::phpdoc::docs::*;
use crate::php::phpdoc::names::*;
use crate::php::phpdoc::tree::*;

/// Appends the symbols of the members of one class-like declaration to `symbols`, in document
/// order.
pub(crate) fn members(
    ctx: &Ctx,
    path: &str,
    node: &Node,
    fq: &str,
    ns: &str,
    symbols: &mut Vec<Symbol>,
) {
    for m in node.children.iter() {
        if m.child("inherited_from").is_some() {
            continue;
        }
        match m.name.as_str() {
            "method" => {
                let name = m.child_text("name");
                let kind = if name == "__construct" {
                    Kind::Constructor
                } else {
                    Kind::Method
                };
                let id = format!("{fq}::{name}()");
                let s = callable(ctx, path, id, kind, &name, Some(fq), m, ns);
                symbols.push(s);
            }
            "property" => symbols.push(property(ctx, path, fq, m, ns)),
            "constant" => symbols.push(constant(path, fq, m)),
            _ => {}
        }
    }
}

/// One property member: its visibility, docs, location, native-style type from `@var` and default.
fn property(ctx: &Ctx, path: &str, fq: &str, m: &Node, ns: &str) -> Symbol {
    let name = m.child_text("name");
    let doc = docblock(m);
    let mut s = Symbol::new(format!("{fq}::${name}"), Kind::Property, &name);
    s.parent = Some(fq.to_string());
    s.visibility = Visibility::from_php(m.attr("visibility"));
    set_docs(&mut s, doc.as_ref());
    s.location = location(path, m);
    s.ty = doc.as_ref().and_then(|d| {
        d.tags
            .iter()
            .find(|t| t.name == "var")
            .map(|t| DocTag::split_type(&t.body).0)
            .filter(|t| !t.is_empty())
            .map(|t| ctx.type_ref(&t, false, ns, None))
    });
    s.value = m
        .child("default")
        .map(|d| d.text.trim().to_string())
        .filter(|d| !d.is_empty());
    s
}

/// One class constant member: its visibility, docs, location and value text.
fn constant(path: &str, fq: &str, m: &Node) -> Symbol {
    let name = m.child_text("name");
    let doc = docblock(m);
    let mut s = Symbol::new(format!("{fq}::{name}"), Kind::Constant, &name);
    s.parent = Some(fq.to_string());
    s.visibility = Visibility::from_php(m.attr("visibility"));
    set_docs(&mut s, doc.as_ref());
    s.location = location(path, m);
    s.value = Some(m.child_text("value")).filter(|v| !v.is_empty());
    s
}
