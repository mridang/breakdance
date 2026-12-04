//! Conversion of the language's model ([`crate::languages::php::model`]) into symbols. The
//! decisions:
//! - Ids are built from names only: `Ns\Cls`, `Ns\Cls::method()`, `Ns\Cls::$prop`,
//!   `Ns\Cls::CONST` (PHP has no overloading, so no parameter list in the id).
//! - A class is listed once per source location, so duplicate class names are collapsed (first
//!   wins) and the drop is reported in `unresolved`.
//! - Docblocks are parsed here: `@internal` sets `internal`, `@deprecated` (and the page's
//!   deprecated label) sets `deprecated`, `@throws` fills `signature.throws`. Docblock
//!   `@param`/`@return`/`@var` types (generics such as `array<string, string>`) go to `ext`
//!   (`param_doc_types`, `return_doc_type`, `doc_type`) because the native type stays the
//!   contract; docs text keeps the description only.
//! - Constants and property defaults are kept as PHP source text in `value`.
//! - `TypeRef.origin`: scalars and pseudo-types are Builtin; classes found in the input are
//!   Internal (with `target`); names under the package root that the input lacks (the input may be
//!   a subset) are Internal without `target`; global-namespace names and a list of well-known
//!   stdlib classes are Builtin; short relative names the input cannot place (unresolved `use`
//!   imports) stay Unknown; the rest are External. Relative docblock names are resolved against the
//!   declaring namespace only.
//! - Generic type parameters in scope (`@template` on the class or method, or on the enclosing
//!   class of a member) are `TypeParam` with no `target`, including inside `args` and the docblock
//!   `ext` types.
//! - The package name is the longest common namespace prefix of all classes.
//! - The `ext` values are built only through [`crate::languages::php::ext::Ext`].

use crate::languages::php::doc::{Doc, MethodDocs};
use crate::languages::php::ext::{Ext, Field};
use crate::languages::php::model::{
    Class, ClassConst, ClassKind, Input, Literal, Method, Parameter, Prop, Ty,
};
use crate::languages::php::types::{Ctx, Namespace, Scope};
use crate::model::*;
use anyhow::Result;
use std::collections::BTreeMap;

impl Input {
    /// Converts the input into a PHP [`Snapshot`]. A class is listed once per name: a repeated name
    /// is dropped and reported, so the first entry wins.
    pub(crate) fn snapshot(self) -> Result<Snapshot> {
        let (classes, dropped) = unique_classes(&self.classes);
        let names: Vec<&str> = classes.iter().map(|c| c.name.as_str()).collect();
        let ctx = Ctx::new(&names);
        let class_symbols = classes.iter().flat_map(|c| c.symbols(&ctx));
        let function_symbols = self.functions.iter().map(|f| {
            let ns = Namespace::of(&f.name).as_str();
            f.symbol(&ctx, None, ns, &Scope::default())
        });
        let symbols = sort_symbols(Scope::mark_all(
            class_symbols.chain(function_symbols).collect(),
        ));
        let unresolved = sort_unresolved(
            dropped
                .into_iter()
                .chain([Unresolved {
                    symbol: None,
                    reason: "the emitter does not dump namespace-level constants".into(),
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
}

/// The classes that are kept, in input order, and the notes for those that are dropped. An unnamed
/// entry and a repeated name (a class is listed once per source location) are dropped and recorded.
fn unique_classes(classes: &[Class]) -> (Vec<&Class>, Vec<Unresolved>) {
    let key = |c: &Class| c.name.to_ascii_lowercase();
    // Collected in reverse, so the earliest index of each name is the one that stays.
    let first: BTreeMap<String, usize> = classes
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, c)| !c.name.is_empty())
        .map(|(i, c)| (key(c), i))
        .collect();
    let kept = classes
        .iter()
        .enumerate()
        .filter(|(i, c)| !c.name.is_empty() && first[&key(c)] == *i)
        .map(|(_, c)| c)
        .collect();
    let notes = classes
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            if c.name.is_empty() {
                Some(Unresolved {
                    symbol: None,
                    reason: "class entry without a name skipped".into(),
                })
            } else if first[&key(c)] != i {
                Some(Unresolved {
                    symbol: Some(c.name.clone()),
                    reason: "duplicate class entry in the dump ignored".into(),
                })
            } else {
                None
            }
        })
        .collect();
    (kept, notes)
}

/// The symbols sorted by id. Symbols with the same id keep their order.
pub(crate) fn sort_symbols(symbols: Vec<Symbol>) -> Vec<Symbol> {
    symbols
        .into_iter()
        .enumerate()
        .map(|(i, s)| ((s.id.clone(), i), s))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect()
}

/// The notes sorted by symbol and then by reason. Equal notes keep their order.
pub(crate) fn sort_unresolved(notes: Vec<Unresolved>) -> Vec<Unresolved> {
    notes
        .into_iter()
        .enumerate()
        .map(|(i, u)| ((u.symbol.clone(), u.reason.clone(), i), u))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect()
}

/// The symbol every declaration starts from: its id, kind, name and parent, its docs, deprecation
/// and internal flag read from the raw docblock, and the parsed docblock for the fields the caller
/// still reads.
fn declaration(
    id: String,
    kind: Kind,
    name: &str,
    parent: Option<&str>,
    raw_doc: Option<&str>,
    flag: bool,
) -> (Symbol, Option<Doc>) {
    let doc = raw_doc.map(Doc::parse);
    let symbol = Symbol {
        parent: parent.map(String::from),
        deprecated: Deprecation::read(doc.as_ref(), flag),
        internal: doc.as_ref().is_some_and(|d| d.has_tag("internal")),
        docs: doc
            .as_ref()
            .map(|d| d.description.clone())
            .filter(|d| !d.is_empty()),
        ..Symbol::new(id, kind, name)
    };
    (symbol, doc)
}

/// The docblock type of a property or constant, from its `@var` tag, when it has one.
fn var_doc_type(doc: Option<&Doc>, ctx: &Ctx, ns: &str, scope: &Scope) -> Option<Field> {
    doc.and_then(|d| d.tag("var"))
        .and_then(|t| t.doc_type(ctx, ns, scope))
        .map(Field::Type)
}

/// The modifier words that hold, in the order given.
fn modifier_words(words: &[(&str, bool)]) -> Vec<String> {
    words
        .into_iter()
        .filter(|(_, on)| *on)
        .map(|(word, _)| word.to_string())
        .collect()
}

impl ClassKind {
    /// The model kind of the entry.
    fn model_kind(self) -> Kind {
        match self {
            ClassKind::Class => Kind::Class,
            ClassKind::Interface => Kind::Interface,
            ClassKind::Trait => Kind::Trait,
            ClassKind::Enum => Kind::Enum,
        }
    }
}

impl Visibility {
    /// Maps a PHP visibility word to the model visibility; an unknown word (such as the empty word
    /// of a namespace-level function) is unknown.
    pub(crate) fn from_php(word: &str) -> Visibility {
        match word {
            "public" => Visibility::Public,
            "protected" => Visibility::Protected,
            "private" => Visibility::Private,
            _ => Visibility::Unknown,
        }
    }
}

impl Class {
    /// Every symbol of the class: the class itself, then its constants, properties and methods.
    pub(crate) fn symbols(&self, ctx: &Ctx) -> Vec<Symbol> {
        let ns = Namespace::of(&self.name).as_str();
        let class = self.symbol(ctx, ns);
        let scope = Scope::of(&class.type_params);
        [
            vec![class],
            self.constants
                .iter()
                .map(|k| k.symbol(ctx, self, ns, &scope))
                .collect(),
            self.properties
                .iter()
                .map(|p| p.symbol(ctx, self, ns, &scope))
                .collect(),
            self.methods
                .iter()
                .map(|m| m.symbol(ctx, Some(self), ns, &scope))
                .collect(),
        ]
        .concat()
    }

    /// The class-level symbol: kind, modifiers, docs and template parameters, with the input fields
    /// kept in `ext`. `ns` is the namespace the class is declared in.
    fn symbol(&self, ctx: &Ctx, ns: &str) -> Symbol {
        let short = self.name.rsplit('\\').next().unwrap_or(&self.name);
        let kind = self.kind.model_kind();
        let (symbol, doc) = declaration(
            self.name.clone(),
            kind,
            short,
            None,
            self.doc_comment.as_deref(),
            false,
        );
        let ext = Ext::default()
            .set_some("file", self.file.as_ref().map(|f| Field::Text(f.clone())))
            .raw("", self.doc_comment.as_deref(), false, false)
            .set("kind", Field::Text(self.kind.as_str().into()))
            .flag("abstract", self.is_abstract)
            .flag("final", self.is_final);
        Symbol {
            visibility: Visibility::Public,
            modifiers: modifier_words(&[
                ("abstract", self.is_abstract && kind == Kind::Class),
                ("final", self.is_final),
            ]),
            ext: ext.into_values(),
            type_params: TypeParam::from_doc(ctx, doc.as_ref(), ns),
            ..symbol
        }
    }
}

impl ClassConst {
    /// Builds the symbol of this constant of `class`. `scope` holds the class's type parameters.
    fn symbol(&self, ctx: &Ctx, class: &Class, ns: &str, scope: &Scope) -> Symbol {
        let (symbol, doc) = declaration(
            format!("{}::{}", class.name, self.name),
            Kind::Constant,
            &self.name,
            Some(&class.name),
            self.doc_comment.as_deref(),
            self.deprecated,
        );
        let ext = Ext::default()
            .raw(
                &self.visibility,
                self.doc_comment.as_deref(),
                self.ty.as_ref().is_some_and(|t| t.nullable),
                false,
            )
            .flag("final", self.is_final)
            .flag("deprecated", self.deprecated)
            .set_some("doc_type", var_doc_type(doc.as_ref(), ctx, ns, scope));
        Symbol {
            visibility: Visibility::from_php(&self.visibility),
            modifiers: modifier_words(&[("final", self.is_final)]),
            ty: self.ty.as_ref().map(|t| t.native(ctx, ns)),
            value: Some(self.value.render()),
            ext: ext.into_values(),
            ..symbol
        }
    }
}

impl Prop {
    /// Builds the symbol of this property of `class`, keyed by its `$name`. `scope` holds the
    /// class's type parameters.
    fn symbol(&self, ctx: &Ctx, class: &Class, ns: &str, scope: &Scope) -> Symbol {
        let (symbol, doc) = declaration(
            format!("{}::${}", class.name, self.name),
            Kind::Property,
            &self.name,
            Some(&class.name),
            self.doc_comment.as_deref(),
            self.deprecated,
        );
        let ext = Ext::default()
            .raw(&self.visibility, self.doc_comment.as_deref(), false, false)
            .flag("static", self.is_static)
            .flag("readonly", self.readonly)
            .flag("has_default", self.has_default)
            .flag("deprecated", self.deprecated)
            .set_some("doc_type", var_doc_type(doc.as_ref(), ctx, ns, scope));
        Symbol {
            visibility: Visibility::from_php(&self.visibility),
            modifiers: modifier_words(&[("static", self.is_static), ("readonly", self.readonly)]),
            value: self.has_default.then(|| self.default.render()),
            ext: ext.into_values(),
            ..symbol
        }
    }
}

impl Method {
    /// Builds the symbol of this callable: a method of `owner`, or a namespace-level function when
    /// `owner` is `None`. `class_scope` holds the type parameters of the declaring class. The id is
    /// `Class::name()`, and a `__construct` is a constructor.
    fn symbol(&self, ctx: &Ctx, owner: Option<&Class>, ns: &str, class_scope: &Scope) -> Symbol {
        let kind = match owner {
            None => Kind::Function,
            Some(_) if self.name.eq_ignore_ascii_case("__construct") => Kind::Constructor,
            Some(_) => Kind::Method,
        };
        let owner_name = owner.map(|c| c.name.as_str());
        let id = match owner_name {
            Some(name) => format!("{name}::{}()", self.name),
            None => self.name.clone(),
        };
        let short = self.name.rsplit('\\').next().unwrap_or(&self.name);
        let (symbol, doc) = declaration(
            id,
            kind,
            short,
            owner_name,
            self.doc_comment.as_deref(),
            self.deprecated,
        );
        let type_params = TypeParam::from_doc(ctx, doc.as_ref(), ns);
        let scope = Scope::of(&type_params).with(class_scope);
        let in_interface = owner.is_some_and(|c| c.kind == ClassKind::Interface);
        let MethodDocs {
            param_types,
            return_type,
            throws,
        } = MethodDocs::read(ctx, doc.as_ref(), ns, &scope);

        let ext = Ext::default()
            .raw(
                &self.visibility,
                self.doc_comment.as_deref(),
                false,
                self.return_type.as_ref().is_some_and(|t| t.nullable),
            )
            .flag("static", self.is_static)
            .flag("abstract", self.is_abstract)
            .flag("final", self.is_final)
            .flag("deprecated", self.deprecated)
            .set_some(
                "parameters",
                (!self.parameters.is_empty()).then(|| {
                    Field::Array(self.parameters.iter().map(Parameter::input_field).collect())
                }),
            )
            .set_some(
                "param_doc_types",
                (!param_types.is_empty()).then(|| {
                    Field::Object(
                        param_types
                            .into_iter()
                            .map(|(name, t)| (name, Field::Type(t)))
                            .collect(),
                    )
                }),
            )
            .set_some("return_doc_type", return_type.map(Field::Type))
            .set_some("line", self.line.map(Field::Number));

        Symbol {
            visibility: Visibility::from_php(&self.visibility),
            type_params,
            modifiers: modifier_words(&[
                ("static", self.is_static),
                ("abstract", self.is_abstract && !in_interface),
                ("final", self.is_final),
            ]),
            ext: ext.into_values(),
            signature: Some(Signature {
                params: self.parameters.iter().map(|p| p.native(ctx, ns)).collect(),
                returns: self.return_type.as_ref().map(|t| t.native(ctx, ns)),
                throws,
            }),
            ..symbol
        }
    }
}

impl Parameter {
    /// The native parameter: its kind from the variadic and by-reference flags.
    fn native(&self, ctx: &Ctx, ns: &str) -> Param {
        let kind = if self.variadic {
            ParamKind::Variadic
        } else if self.by_ref {
            ParamKind::ByRef
        } else {
            ParamKind::Positional
        };
        Param {
            name: self.name.clone(),
            kind,
            ty: self.ty.as_ref().map(|t| t.native(ctx, ns)),
            optional: self.optional || self.variadic,
            default: self.default.clone(),
        }
    }

    /// The parameter as the input holds it, one object of the callable's `parameters` in `ext`. Its
    /// flags are kept only when they are true.
    fn input_field(&self) -> Field {
        let flags = [
            (
                "type_nullable",
                self.ty.as_ref().is_some_and(|t| t.nullable),
            ),
            ("optional", self.optional),
            ("variadic", self.variadic),
            ("byRef", self.by_ref),
        ];
        Field::Object(
            [("name".to_string(), Field::Text(self.name.clone()))]
                .into_iter()
                .chain(
                    self.position
                        .map(|n| ("position".to_string(), Field::Number(n))),
                )
                .chain(
                    flags
                        .into_iter()
                        .filter(|(_, on)| *on)
                        .map(|(key, _)| (key.to_string(), Field::Flag(true))),
                )
                .collect(),
        )
    }
}

impl Ty {
    /// The native type, resolved in the namespace `ns` it is declared in.
    fn native(&self, ctx: &Ctx, ns: &str) -> TypeRef {
        ctx.type_ref(&self.text, true, ns, Some(self.nullable))
    }
}

impl Literal {
    /// The value as PHP source text, as a default or a constant value is shown.
    pub(crate) fn render(&self) -> String {
        match self {
            Literal::Null => "null".into(),
            Literal::Bool(b) => b.to_string(),
            Literal::Int(n) => n.to_string(),
            Literal::Float(f) => float_text(*f),
            Literal::Str(s) => format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")),
        }
    }
}

/// A finite float as serde_json writes it (`1.0`, `1e+16`, `1000000000000000.0`). The text is taken
/// from serde_json's number writer so it stays byte-identical: a hand-written shortest-digits
/// layout differs from it on some 17-digit values.
fn float_text(f: f64) -> String {
    serde_json::Number::from_f64(f).map_or_else(|| "null".into(), |n| n.to_string())
}

#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
