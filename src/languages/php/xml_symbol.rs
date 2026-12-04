//! The symbols of a phpDocumentor `structure.xml`: each class-like declaration with its members,
//! the namespace-level functions and the constants, read from the element tree (`xml`) and sorted
//! by id. phpDocumentor XML has no native types, so the snapshot says so.

use crate::languages::php::convert::{sort_symbols, sort_unresolved};
use crate::languages::php::doc::{Doc, DocTag};
use crate::languages::php::types::{Ctx, Namespace, Scope};
use crate::languages::php::xml::XmlNode;
use crate::model::*;
use anyhow::Result;
use std::collections::BTreeMap;

/// A declaration element and the path of the file that holds it.
#[derive(Clone, Copy)]
struct Declaration<'a> {
    /// The path of the file the declaration is in.
    file: &'a str,
    /// The declaration element.
    element: &'a XmlNode,
}

impl<'a> Declaration<'a> {
    /// The tag name of the declaration, such as `class` or `function`.
    fn kind(&self) -> &'a str {
        self.element.name()
    }

    /// The fully qualified name with its leading backslash dropped. It is the full name when the
    /// project gives one, and the namespace and name joined otherwise.
    fn full_name(&self) -> String {
        let full = self.element.child_text("full_name");
        let full = if full.is_empty() {
            format!(
                "{}\\{}",
                self.element.attr("namespace"),
                self.element.child_text("name")
            )
        } else {
            full
        };
        full.trim_start_matches('\\').to_string()
    }

    /// The last segment of the fully qualified name.
    fn short_name(&self) -> String {
        self.full_name()
            .rsplit('\\')
            .next()
            .unwrap_or_default()
            .to_string()
    }

    /// Where the declaration sits, from its `line` attribute.
    fn location(&self) -> Option<Location> {
        self.element.location(self.file)
    }
}

/// The snapshot of a phpDocumentor project: the classes and their members, the namespace-level
/// functions and the constants, sorted by id.
pub(crate) fn snapshot(root: &XmlNode) -> Result<Snapshot> {
    let decls: Vec<Declaration<'_>> = root
        .all("file")
        .flat_map(|file| {
            let path = file.attr("path");
            file.children().iter().map(move |node| Declaration {
                file: path,
                element: node,
            })
        })
        .collect();
    let class_decls: Vec<Declaration<'_>> = decls
        .iter()
        .copied()
        .filter(|d| matches!(d.kind(), "class" | "interface" | "trait" | "enum"))
        .collect();
    let (classes, dropped) = unique_classes(&class_decls);
    let names: Vec<String> = classes.iter().map(Declaration::full_name).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let ctx = Ctx::new(&refs);

    let symbols: Vec<Symbol> = classes
        .iter()
        .flat_map(|c| class_symbols(*c, &ctx))
        .chain(
            decls
                .iter()
                .filter(|d| d.kind() == "function")
                .map(|f| function_symbol(*f, &ctx)),
        )
        .chain(
            decls
                .iter()
                .filter(|d| d.kind() == "constant")
                .map(|c| constant_symbol(*c)),
        )
        .collect();

    let symbols = sort_symbols(Scope::mark_all(symbols));
    let unresolved = sort_unresolved(
        dropped
            .into_iter()
            .chain([Unresolved {
                symbol: None,
                reason:
                    "phpDocumentor XML has no native types: returns come from @return only, and \
                property static/readonly flags are not in the file"
                        .into(),
            }])
            .collect(),
    );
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

/// The class-like declarations with each name kept once, the first one, and the notes for those
/// that are dropped. A declaration with no name, and a repeated name, are recorded as unresolved.
fn unique_classes<'a>(classes: &[Declaration<'a>]) -> (Vec<Declaration<'a>>, Vec<Unresolved>) {
    let key = |d: &Declaration<'_>| d.full_name().to_ascii_lowercase();
    let first: BTreeMap<String, usize> = classes
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, d)| !d.full_name().is_empty())
        .map(|(i, d)| (key(d), i))
        .collect();
    let kept = classes
        .iter()
        .enumerate()
        .filter(|(i, d)| !d.full_name().is_empty() && first[&key(d)] == *i)
        .map(|(_, d)| *d)
        .collect();
    let notes = classes
        .iter()
        .enumerate()
        .filter_map(|(i, d)| {
            let fq = d.full_name();
            if fq.is_empty() {
                Some(Unresolved {
                    symbol: None,
                    reason: format!("unnamed <{}> in {} skipped", d.kind(), d.file),
                })
            } else if first[&key(d)] != i {
                Some(Unresolved {
                    symbol: Some(fq),
                    reason: "declared more than once in the input; first declaration kept".into(),
                })
            } else {
                None
            }
        })
        .collect();
    (kept, notes)
}

/// The symbols of one class-like declaration: the class, then its members.
fn class_symbols(decl: Declaration<'_>, ctx: &Ctx) -> Vec<Symbol> {
    let fq = decl.full_name();
    let members = decl
        .element
        .children()
        .iter()
        .filter(|m| m.child("inherited_from").is_none())
        .filter_map(|m| match m.name() {
            "method" => Some(method_symbol(decl, m, ctx)),
            "property" => Some(property_symbol(decl, m, ctx)),
            "constant" => Some(class_constant_symbol(decl, m)),
            _ => None,
        });
    std::iter::once(class_symbol(decl, &fq, ctx))
        .chain(members)
        .collect()
}

/// The symbol of a class-like declaration, its id being the fully qualified name.
fn class_symbol(decl: Declaration<'_>, fq: &str, ctx: &Ctx) -> Symbol {
    let ns = Namespace::of(fq).as_str();
    let node = decl.element;
    let kind = match decl.kind() {
        "interface" => Kind::Interface,
        "trait" => Kind::Trait,
        "enum" => Kind::Enum,
        _ => Kind::Class,
    };
    let docs = Docs::of(node);
    let symbol = docs.apply(Symbol {
        visibility: Visibility::Public,
        modifiers: modifier_words(&[
            ("abstract", kind == Kind::Class && node.flag("abstract")),
            ("final", node.flag("final")),
        ]),
        ..Symbol::new(fq, kind, decl.short_name())
    });
    let supertypes = ["extends", "implements"]
        .into_iter()
        .flat_map(|relation| {
            node.all(relation).map(move |e| Supertype {
                relation: relation.into(),
                ty: ctx.type_ref(e.trimmed_text(), false, ns, Some(false)),
            })
        })
        .collect();
    Symbol {
        location: decl.location(),
        type_params: TypeParam::from_doc(ctx, docs.doc(), ns),
        supertypes,
        ..symbol
    }
}

/// The modifier words that hold, in the order given.
fn modifier_words(words: &[(&str, bool)]) -> Vec<String> {
    words
        .iter()
        .filter(|(_, on)| *on)
        .map(|(word, _)| word.to_string())
        .collect()
}

/// The symbol of a method of a class, with the id `Class::name()`. A `__construct` is a
/// constructor.
fn method_symbol(class: Declaration<'_>, element: &XmlNode, ctx: &Ctx) -> Symbol {
    let class_name = class.full_name();
    let ns = Namespace::of(&class_name).as_str();
    let name = element.child_text("name");
    let kind = if name == "__construct" {
        Kind::Constructor
    } else {
        Kind::Method
    };
    let symbol = Symbol {
        parent: Some(class_name.clone()),
        ..Symbol::new(format!("{class_name}::{name}()"), kind, name)
    };
    callable(symbol, class.file, element, ctx, ns)
}

/// The symbol of a namespace-level function, with the id `name()`. It is public.
fn function_symbol(decl: Declaration<'_>, ctx: &Ctx) -> Symbol {
    let fq = decl.full_name();
    let ns = Namespace::of(&fq).as_str();
    let symbol = Symbol::new(format!("{fq}()"), Kind::Function, decl.short_name());
    let symbol = callable(symbol, decl.file, decl.element, ctx, ns);
    Symbol {
        visibility: Visibility::Public,
        ..symbol
    }
}

/// Fills a symbol with what a callable element says: its visibility, modifiers, docs, location,
/// template parameters and signature. The caller sets its id, kind, name and parent.
fn callable(symbol: Symbol, file: &str, element: &XmlNode, ctx: &Ctx, ns: &str) -> Symbol {
    let docs = Docs::of(element);
    let symbol = docs.apply(symbol);
    Symbol {
        visibility: Visibility::from_php(element.attr("visibility")),
        modifiers: modifier_words(&[
            ("static", element.flag("static")),
            ("abstract", element.flag("abstract")),
            ("final", element.flag("final")),
        ]),
        location: element.location(file),
        type_params: TypeParam::from_doc(ctx, docs.doc(), ns),
        signature: Some(Signature {
            params: element
                .all("argument")
                .map(|a| argument(a, ctx, ns))
                .collect(),
            returns: docs.return_type(ctx, ns),
            throws: docs.throws(ctx, ns),
        }),
        ..symbol
    }
}

/// One `argument` element of a callable, read as a parameter.
fn argument(element: &XmlNode, ctx: &Ctx, ns: &str) -> Param {
    let default = element
        .child("default")
        .map(|d| d.trimmed_text().to_string())
        .filter(|d| !d.is_empty());
    Param {
        name: element.child_text("name"),
        kind: if element.flag("by_reference") {
            ParamKind::ByRef
        } else {
            ParamKind::Positional
        },
        ty: element
            .child("type")
            .map(|t| ctx.type_ref(t.trimmed_text(), false, ns, None)),
        optional: default.is_some(),
        default,
    }
}

/// The symbol of a property of a class, with the id `Class::$name`.
fn property_symbol(class: Declaration<'_>, element: &XmlNode, ctx: &Ctx) -> Symbol {
    let class_name = class.full_name();
    let ns = Namespace::of(&class_name).as_str();
    let name = element.child_text("name");
    let docs = Docs::of(element);
    let symbol = Symbol {
        parent: Some(class_name.clone()),
        visibility: Visibility::from_php(element.attr("visibility")),
        location: element.location(class.file),
        ty: docs.var_type().map(|t| ctx.type_ref(&t, false, ns, None)),
        value: element
            .child("default")
            .map(|d| d.trimmed_text().to_string())
            .filter(|d| !d.is_empty()),
        ..Symbol::new(format!("{class_name}::${name}"), Kind::Property, name)
    };
    docs.apply(symbol)
}

/// The symbol of a constant of a class, with the id `Class::NAME`.
fn class_constant_symbol(class: Declaration<'_>, element: &XmlNode) -> Symbol {
    let class_name = class.full_name();
    let name = element.child_text("name");
    let docs = Docs::of(element);
    let symbol = Symbol {
        parent: Some(class_name.clone()),
        visibility: Visibility::from_php(element.attr("visibility")),
        location: element.location(class.file),
        value: Some(element.child_text("value")).filter(|v| !v.is_empty()),
        ..Symbol::new(format!("{class_name}::{name}"), Kind::Constant, name)
    };
    docs.apply(symbol)
}

/// The symbol of a namespace-level constant, its id being the fully qualified name.
fn constant_symbol(decl: Declaration<'_>) -> Symbol {
    let docs = Docs::of(decl.element);
    let symbol = Symbol {
        visibility: Visibility::Public,
        location: decl.location(),
        value: Some(decl.element.child_text("value")).filter(|v| !v.is_empty()),
        ..Symbol::new(decl.full_name(), Kind::Constant, decl.short_name())
    };
    docs.apply(symbol)
}

/// The docblock of a node: its description and tags, read into the parsed docblock that sets the
/// symbol's docs, deprecation and internal flag and that the type reads come from.
struct Docs(Option<Doc>);

impl Docs {
    /// The docblock child of the owner. Its long description joins the description after a blank
    /// line. A node without a docblock element has none.
    fn of(owner: &XmlNode) -> Self {
        let Some(block) = owner.child("docblock") else {
            return Self(None);
        };
        let description = block.child_text("description");
        let long = block.child_text("long-description");
        let description = if long.is_empty() {
            description
        } else {
            format!("{description}\n\n{long}").trim().to_string()
        };
        Self(Some(Doc {
            description,
            tags: block.all("tag").map(doc_tag).collect(),
        }))
    }

    /// The parsed docblock, when the node has one.
    fn doc(&self) -> Option<&Doc> {
        self.0.as_ref()
    }

    /// The tags of the docblock, or none.
    fn tags(&self) -> &[DocTag] {
        self.0.as_ref().map_or(&[], |d| d.tags.as_slice())
    }

    /// Sets the description, deprecation and internal flags of a symbol.
    fn apply(&self, s: Symbol) -> Symbol {
        Symbol {
            deprecated: Deprecation::read(self.doc(), false),
            internal: self.tags().iter().any(|t| t.name == "internal"),
            docs: self
                .doc()
                .map(|d| d.description.clone())
                .filter(|d| !d.is_empty()),
            ..s
        }
    }

    /// The type of the `@var` tag, when it names one.
    fn var_type(&self) -> Option<String> {
        self.tags()
            .iter()
            .find(|t| t.name == "var")
            .map(|t| DocTag::split_type(&t.body).0)
            .filter(|t| !t.is_empty())
    }

    /// The first non-empty type of an `@return` tag, resolved in the namespace.
    fn return_type(&self, ctx: &Ctx, ns: &str) -> Option<TypeRef> {
        self.tags()
            .iter()
            .filter(|t| t.name == "return")
            .map(|t| DocTag::split_type(&t.body).0)
            .find(|t| !t.is_empty())
            .map(|t| ctx.type_ref(&t, false, ns, None))
    }

    /// The types of the `@throws` tags in document order, each one kept once.
    fn throws(&self, ctx: &Ctx, ns: &str) -> Vec<TypeRef> {
        self.tags()
            .iter()
            .filter(|t| t.name == "throws")
            .map(|t| DocTag::split_type(&t.body).0)
            .filter(|ty| !ty.is_empty())
            .fold(vec![], |thrown: Vec<TypeRef>, ty| {
                let t = ctx.type_ref(&ty, false, ns, Some(false));
                if thrown.iter().any(|x| x.text == t.text) {
                    thrown
                } else {
                    thrown.into_iter().chain([t]).collect()
                }
            })
    }
}

/// One `tag` element of a docblock, rebuilt as the `@name type $var description` body that the
/// docblock readers parse: its type, variable and description attributes joined in that order,
/// leaving out the ones that are empty.
fn doc_tag(element: &XmlNode) -> DocTag {
    let body = [
        element.attr("type"),
        element.attr("variable"),
        element.attr("description"),
    ]
    .into_iter()
    .filter(|p| !p.is_empty())
    .collect::<Vec<_>>()
    .join(" ");
    DocTag {
        name: element.attr("name").to_string(),
        body,
    }
}
