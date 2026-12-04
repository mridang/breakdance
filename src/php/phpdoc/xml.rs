//! The phpDocumentor `structure.xml` reader: one snapshot from the project tree, with the classes,
//! their members, the namespace-level functions and the constants.

use crate::model::*;
use crate::php::convert::ctx::*;
use crate::php::convert::namespace::Namespace;
use crate::php::convert::scope::Scope;
use crate::php::phpdoc::callable::*;
use crate::php::phpdoc::class::*;
use crate::php::phpdoc::decls::*;
use crate::php::phpdoc::docs::*;
use crate::php::phpdoc::members::*;
use crate::php::phpdoc::names::*;
use crate::php::phpdoc::parse::*;
use anyhow::Result;

/// Parse a phpDocumentor 3.10 `structure.xml` into a [`Snapshot`].
pub fn adapt_xml(input: &str) -> Result<Snapshot> {
    let project = parse_tree(input)?;
    let mut unresolved: Vec<Unresolved> = vec![];
    let (decls, functions, constants) = collect_declarations(&project);
    let uniq = unique_declarations(decls, &mut unresolved);

    let names: Vec<&str> = uniq.iter().map(|(_, _, fq)| fq.as_str()).collect();
    let ctx = Ctx {
        classes: uniq
            .iter()
            .map(|(_, _, fq)| (fq.to_ascii_lowercase(), fq.clone()))
            .collect(),
        package: Namespace::common(&names),
    };

    let mut symbols: Vec<Symbol> = vec![];
    for (path, node, fq) in &uniq {
        let ns = Namespace::of(fq).as_str();
        symbols.push(class_symbol(&ctx, path, node, fq, ns));
        members(&ctx, path, node, fq, ns, &mut symbols);
    }
    for (path, node) in functions {
        let fq = fqsen(node);
        let short = fq.rsplit('\\').next().unwrap_or(&fq).to_string();
        let ns = Namespace::of(&fq).as_str();
        let id = format!("{fq}()");
        let mut s = callable(&ctx, path, id, Kind::Function, &short, None, node, ns);
        s.visibility = Visibility::Public;
        symbols.push(s);
    }
    for (path, node) in constants {
        let fq = fqsen(node);
        let short = fq.rsplit('\\').next().unwrap_or(&fq).to_string();
        let doc = docblock(node);
        let mut s = Symbol::new(fq.clone(), Kind::Constant, &short);
        s.visibility = Visibility::Public;
        set_docs(&mut s, doc.as_ref());
        s.location = location(path, node);
        s.value = Some(node.child_text("value")).filter(|v| !v.is_empty());
        symbols.push(s);
    }

    Scope::mark_all(&mut symbols);
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.push(Unresolved {
        symbol: None,
        reason: "phpDocumentor XML has no native types: returns come from @return only, and \
        property static/readonly flags are not in the file"
            .into(),
    });
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));

    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "php".into(),
        package: ctx.package,
        source: SourceInfo {
            tool: "phpDocumentor".into(),
            tool_version: None,
            format_version: None,
        },
        symbols,
        unresolved,
    })
}
