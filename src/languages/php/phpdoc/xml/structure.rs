//! The snapshot of a phpDocumentor project: the classes and their members, the namespace-level
//! functions and the constants, sorted by id.

use super::class_symbol::ClassSymbol;
use super::constant::Constant;
use super::declaration::Declaration;
use super::declarations::Declarations;
use super::document::Document;
use super::function::Function;
use super::members::Members;
use super::project::Project;
use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::namespace::Namespace;
use crate::languages::php::convert::scope::Scope;
use crate::model::*;
use anyhow::Result;

/// The project of one document, read into one snapshot.
pub(crate) struct Structure<'a> {
    project: Project<'a>,
}

impl<'a> Structure<'a> {
    pub(crate) fn new(document: &'a Document) -> Self {
        Self {
            project: document.project(),
        }
    }

    /// The snapshot of the project. phpDocumentor XML has no native types, so the snapshot says so.
    pub(crate) fn snapshot(&self) -> Result<Snapshot> {
        let declarations = Declarations::collect(&self.project);
        let mut unresolved: Vec<Unresolved> = vec![];
        let classes = declarations.unique_classes(&mut unresolved);
        let names: Vec<String> = classes.iter().map(Declaration::full_name).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let ctx = Ctx {
            classes: names
                .iter()
                .map(|fq| (fq.to_ascii_lowercase(), fq.clone()))
                .collect(),
            package: Namespace::common(&refs),
        };

        let mut symbols: Vec<Symbol> = vec![];
        for class in classes {
            symbols.push(ClassSymbol::new(class).symbol(&ctx));
            symbols.extend(Members::new(class).symbols(&ctx));
        }
        symbols.extend(
            declarations
                .functions()
                .map(|f| Function::new(f).symbol(&ctx)),
        );
        symbols.extend(declarations.constants().map(|c| Constant::new(c).symbol()));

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
}
