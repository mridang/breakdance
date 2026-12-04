//! The phpDocumentor callable builder: one method or namespace-level function, with its signature
//! and docs.

use crate::model::*;
use crate::php::convert::ctx::*;
use crate::php::convert::templates::*;
use crate::php::convert::text::*;
use crate::php::convert::visibility::*;
use crate::php::phpdoc::docs::*;
use crate::php::phpdoc::names::*;
use crate::php::phpdoc::tree::*;

/// Builds the symbol of one phpDocumentor method or namespace-level function, with its signature.
pub(crate) fn callable(
    ctx: &Ctx,
    file: &str,
    id: String,
    kind: Kind,
    name: &str,
    parent: Option<&str>,
    node: &Node,
    ns: &str,
) -> Symbol {
    let doc = docblock(node);
    let mut s = Symbol::new(id, kind, name);
    s.parent = parent.map(String::from);
    s.visibility = vis(node.attr("visibility"));
    if node.flag("static") {
        s.modifiers.push("static".into());
    }
    if node.flag("abstract") {
        s.modifiers.push("abstract".into());
    }
    if node.flag("final") {
        s.modifiers.push("final".into());
    }
    set_docs(&mut s, doc.as_ref());
    s.location = location(file, node);

    let mut params = vec![];
    for a in node.all("argument") {
        let default = a
            .child("default")
            .map(|d| d.text.trim().to_string())
            .filter(|d| !d.is_empty());
        params.push(Param {
            name: a.child_text("name"),
            kind: if a.flag("by_reference") {
                ParamKind::ByRef
            } else {
                ParamKind::Positional
            },
            ty: a
                .child("type")
                .map(|t| ctx.type_ref(t.text.trim(), false, ns, None)),
            optional: default.is_some(),
            default,
        });
    }

    let mut returns = None;
    let mut throws: Vec<TypeRef> = vec![];
    for t in doc.iter().flat_map(|d| d.tags.iter()) {
        match t.name.as_str() {
            "return" => {
                let (ty, _) = take_type(&t.body);
                if !ty.is_empty() && returns.is_none() {
                    returns = Some(ctx.type_ref(&ty, false, ns, None));
                }
            }
            "throws" => {
                let (ty, _) = take_type(&t.body);
                if !ty.is_empty() {
                    let tr = ctx.type_ref(&ty, false, ns, Some(false));
                    if !throws.iter().any(|x| x.text == tr.text) {
                        throws.push(tr);
                    }
                }
            }
            _ => {}
        }
    }
    s.type_params = template_params(ctx, doc.as_ref(), ns);
    s.signature = Some(Signature {
        params,
        returns,
        throws,
    });
    s
}
