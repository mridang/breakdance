//! The class-like symbol of one phpDocumentor declaration: kind, modifiers, docs, location and the
//! supertypes it extends or implements.

use crate::model::*;
use crate::php::convert::ctx::*;
use crate::php::convert::templates::*;
use crate::php::phpdoc::docs::*;
use crate::php::phpdoc::names::*;
use crate::php::phpdoc::tree::*;

/// Builds the symbol of one class, interface, trait or enum declaration. Its `extends` and
/// `implements` entries become supertypes, and its docblock supplies the template parameters.
pub(crate) fn class_symbol(ctx: &Ctx, path: &str, node: &Node, fq: &str, ns: &str) -> Symbol {
    let short = fq.rsplit('\\').next().unwrap_or(fq);
    let kind = match node.name.as_str() {
        "interface" => Kind::Interface,
        "trait" => Kind::Trait,
        "enum" => Kind::Enum,
        _ => Kind::Class,
    };
    let doc = docblock(node);
    let mut cs = Symbol::new(fq.to_string(), kind, short);
    cs.visibility = Visibility::Public;
    if kind == Kind::Class && node.flag("abstract") {
        cs.modifiers.push("abstract".into());
    }
    if node.flag("final") {
        cs.modifiers.push("final".into());
    }
    set_docs(&mut cs, doc.as_ref());
    cs.location = location(path, node);
    cs.type_params = template_params(ctx, doc.as_ref(), ns);
    for e in node.all("extends") {
        cs.supertypes.push(Supertype {
            relation: "extends".into(),
            ty: ctx.type_ref(e.text.trim(), false, ns, Some(false)),
        });
    }
    for i in node.all("implements") {
        cs.supertypes.push(Supertype {
            relation: "implements".into(),
            ty: ctx.type_ref(i.text.trim(), false, ns, Some(false)),
        });
    }
    cs
}
