//! Builds the PHP snapshot from the HTML pages or the `structure.xml`. A class is kept once per
//! name, the first one, and gives its own symbol and its members'; the namespace-level functions,
//! and the XML's constants, follow. Ids are names only, as PHP has no overloading: `Ns\Cls`,
//! `Ns\Cls::m()`, `Ns\Cls::$p` and `Ns\Cls::K`. A type naming a template parameter in reach (the
//! member's own, then its class's) is marked as one, and the HTML symbols keep in `ext` what the
//! page shows beyond the model.

use super::doc::Doc;
use super::page::{Argument, Article, Page};
use super::types::Types;
use super::xml::{Declaration, Xml};
use crate::base::convert::{Ext, Scope, SnapshotBuilder};
use crate::model::{
    Kind, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype, Symbol, TypeRef,
    Unresolved, Visibility,
};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::iter::once;

/// One conversion: the type reader the kept classes' names make.
pub(crate) struct Conversion {
    /// Reads type text against the kept classes.
    types: Types,
}

impl Conversion {
    /// What the HTML pages leave out, noted after every other note.
    const HTML_NOTE: &str = "phpDocumentor HTML omits @internal classes, attributes, docblock \
        types, readonly and promoted flags; extends, implements, traits and enum cases are not \
        read from HTML; a function's `mixed` return is read as undeclared";

    /// What the `structure.xml` cannot carry.
    const XML_NOTE: &str = "phpDocumentor XML has no native types: returns come from @return \
        only, and property static/readonly flags are not in the file";

    /// The snapshot of the HTML pages: their classes, then the functions of their file pages.
    pub(crate) fn pages(pages: &[Page]) -> Snapshot {
        let (classes, files): (Vec<&Page>, Vec<&Page>) =
            pages.iter().partition(|page| page.kind().is_some());
        let (kept, repeated) = Self::unique(classes, |page| page.name().unwrap_or_default());
        let conversion = Self::new(kept.iter().filter_map(|page| page.name()).collect());
        let functions = files.iter().flat_map(|page| page.functions());
        let symbols = kept.iter().flat_map(|page| conversion.class(page));
        let symbols = symbols.chain(functions.map(|f| conversion.callable(f, &Scope::default())));
        let dropped = repeated.into_iter().map(|page| Unresolved {
            symbol: page.name(),
            reason: "duplicate class entry in the dump ignored".into(),
        });
        let note = Self::note("the emitter does not dump namespace-level constants");
        let format = Some("phpdocumentor-html");
        let snapshot = conversion.snapshot(format, symbols, dropped.chain(note));
        let notes = snapshot.unresolved.into_iter();
        Snapshot {
            unresolved: notes.chain(Self::note(Self::HTML_NOTE)).collect(),
            ..snapshot
        }
    }

    /// The snapshot of a `structure.xml`: its classes with their members, then its functions and
    /// its constants.
    pub(crate) fn structure(root: &Xml) -> Snapshot {
        let all = Declaration::all(root);
        let kinds = ["class", "interface", "trait", "enum"];
        let classes = all.iter().copied().filter(|d| kinds.contains(&d.kind()));
        let (unnamed, named): (Vec<Declaration>, Vec<Declaration>) =
            classes.partition(|d| d.full_name().is_empty());
        let (kept, repeated) = Self::unique(named, Declaration::full_name);
        let conversion = Self::new(kept.iter().map(Declaration::full_name).collect());
        let symbols = all.iter().flat_map(|d| match d.kind() {
            "function" => vec![conversion.signed(*d, d.node, None)],
            "constant" => vec![conversion.valued(*d, d.node, None)],
            _ => vec![],
        });
        let symbols = kept
            .iter()
            .flat_map(|d| conversion.declared(*d))
            .chain(symbols);
        let unnamed = unnamed.into_iter().map(|d| Unresolved {
            symbol: None,
            reason: format!("unnamed <{}> in {} skipped", d.kind(), d.file),
        });
        let repeated = repeated.into_iter().map(|d| Unresolved {
            symbol: Some(d.full_name()),
            reason: "declared more than once in the input; first declaration kept".into(),
        });
        let notes = unnamed.chain(repeated).chain(Self::note(Self::XML_NOTE));
        conversion.snapshot(None, symbols, notes)
    }

    /// The conversion of the kept classes, by their fully qualified names.
    fn new(classes: Vec<String>) -> Self {
        Self {
            types: Types::new(&classes),
        }
    }

    /// The items with each name kept once, the first one in any case, and the later ones.
    fn unique<T>(items: Vec<T>, name: impl Fn(&T) -> String) -> (Vec<T>, Vec<T>) {
        let key = |item: &T| name(item).to_ascii_lowercase();
        let keys = items
            .iter()
            .enumerate()
            .rev()
            .map(|(at, item)| (key(item), at));
        let first: BTreeMap<String, usize> = keys.collect();
        let (kept, later): (Vec<(usize, T)>, Vec<(usize, T)>) = (items.into_iter().enumerate())
            .partition(|(at, item)| first.get(&key(item)) == Some(at));
        let items = |pairs: Vec<(usize, T)>| pairs.into_iter().map(|(_, item)| item).collect();
        (items(kept), items(later))
    }

    /// The note of a reason that names no symbol.
    fn note(reason: &str) -> [Unresolved; 1] {
        [Unresolved {
            symbol: None,
            reason: reason.into(),
        }]
    }

    /// The phpDocumentor snapshot of the symbols and notes, in the given input format, sorted by
    /// id and by note, with every note kept.
    fn snapshot(
        &self,
        format: Option<&str>,
        symbols: impl IntoIterator<Item = Symbol>,
        notes: impl IntoIterator<Item = Unresolved>,
    ) -> Snapshot {
        let source = SourceInfo {
            tool: "phpDocumentor".into(),
            tool_version: None,
            format_version: format.map(String::from),
        };
        SnapshotBuilder::new("php", self.types.package())
            .source(source)
            .symbols(symbols)
            .notes(notes)
            .keep_duplicate_notes()
            .build()
    }

    /// The symbols of a class page: the class, then its constants, properties and methods.
    fn class(&self, page: &Page) -> Vec<Symbol> {
        let name = page.name().unwrap_or_default();
        let kind = page.kind().unwrap_or("class");
        let doc = Doc::summary(page.summary());
        let type_params = doc.type_params(&self.types, Types::namespace(&name));
        let scope = Scope::of(&type_params);
        let model = Self::kind(kind);
        let flags = ["abstract", "final"].map(|word| (page.labelled(word), word));
        let abstracted = (flags[0].0 && model == Kind::Class, "abstract");
        let class = Symbol {
            visibility: Visibility::Public,
            modifiers: Self::modifiers(&[abstracted, flags[1]]),
            type_params,
            ..doc.apply(false, Symbol::new(&name, model, Types::short(&name)))
        };
        let ext = Ext::new()
            .text_opt("file", page.file())
            .text_opt("docComment", Self::comment(page.summary()))
            .text("kind", kind);
        let members = page.members().into_iter();
        let members = members.map(|member| match member.member_kind() {
            Some("method") => self.callable(member, &scope),
            _ => self.field(member, &name, &scope),
        });
        let class = Self::flagged(ext, &flags).apply(class);
        once(class).chain(members).collect()
    }

    /// The `ext` entries of a member article: its visibility, its summary as a docblock and its
    /// deprecated flag.
    fn member_ext(article: Article<'_>, visibility: Option<&str>) -> Ext {
        Ext::new()
            .text_opt("visibility", visibility)
            .text_opt("docComment", Self::comment(article.summary()))
            .flag("deprecated", article.deprecated())
    }

    /// A constant or property of a class page: a constant with its native type and its value,
    /// a property with its default when it has one.
    fn field(&self, article: Article<'_>, class: &str, scope: &Scope) -> Symbol {
        let constant = article.member_kind() == Some("constant");
        let name = article.name().unwrap_or("");
        let (id, kind, name) = match constant {
            true => (format!("{class}::{name}"), Kind::Constant, name),
            false => {
                let name = name.trim_start_matches('$');
                (format!("{class}::${name}"), Kind::Property, name)
            }
        };
        let words: &[&str] = if constant {
            &["final"]
        } else {
            &["static", "readonly"]
        };
        let flags: Vec<(bool, &str)> = words.iter().map(|w| (article.has_word(w), *w)).collect();
        let default = article.signature("default");
        let ty = self.native(article.signature("type").filter(|_| constant), scope);
        let doc = Doc::summary(article.summary());
        let symbol = Symbol {
            parent: Some(class.to_string()),
            visibility: Self::visibility(article.visibility()),
            modifiers: Self::modifiers(&flags),
            value: default.or(constant.then_some("")).map(Self::literal),
            ty: ty.clone(),
            ..doc.apply(article.deprecated(), Symbol::new(id, kind, name))
        };
        let ext = Self::member_ext(article, Some(article.visibility()));
        Self::flagged(ext, &flags)
            .flag("type_nullable", Self::nullable(&ty))
            .flag("has_default", !constant && default.is_some())
            .opt_value("doc_type", self.doc_type(&doc, "var", class, scope))
            .apply(symbol)
    }

    /// A method of a class page, or a function of a file page, with `outer` the type parameters
    /// of its class. An interface's methods are abstract.
    fn callable(&self, article: Article<'_>, outer: &Scope) -> Symbol {
        let owner = article.owner();
        let name = article.qualified().unwrap_or_default();
        let ns = Types::namespace(owner.as_deref().unwrap_or(&name));
        let doc = Doc::summary(article.summary());
        let type_params = doc.type_params(&self.types, ns);
        let scope = Scope::of(&type_params).joined(outer);
        let interface = article.in_interface();
        let words = ["static", "abstract", "final"];
        let flags = words.map(|w| (owner.is_some() && article.has_word(w), w));
        let shown = flags.map(|(on, w)| (on || interface && w == "abstract", w));
        let held = flags.map(|(on, w)| (on && !(interface && w == "abstract"), w));
        let returns = self.native(article.returns(), &scope);
        let arguments = article.arguments();
        let kind = match owner {
            None => Kind::Function,
            Some(_) if name.eq_ignore_ascii_case("__construct") => Kind::Constructor,
            Some(_) => Kind::Method,
        };
        let at = owner.as_deref().unwrap_or(&name);
        let id = owner.as_ref().map(|c| format!("{c}::{name}()"));
        let visibility = owner.as_ref().map(|_| article.visibility());
        let base = Symbol::new(id.unwrap_or(name.clone()), kind, Types::short(&name));
        let symbol = Symbol {
            parent: owner.clone(),
            visibility: Self::visibility(visibility.unwrap_or("")),
            modifiers: Self::modifiers(&held),
            signature: Some(Signature {
                params: arguments.iter().map(|a| self.param(*a, &scope)).collect(),
                returns: returns.clone(),
                throws: doc.throws(&self.types, ns, &scope),
            }),
            type_params,
            ..doc.apply(article.deprecated(), base)
        };
        let parse = |ty| self.json(self.types.parse(ty, Some(ns), None, &scope));
        let documented = doc
            .params()
            .into_iter()
            .map(|(param, ty)| (param.into(), parse(ty)));
        let documented: Map<String, Value> = documented.collect();
        let typed = !documented.is_empty();
        let listed = arguments.iter().map(|a| self.argument(*a)).collect();
        Self::flagged(Self::member_ext(article, visibility), &shown)
            .flag("returnType_nullable", Self::nullable(&returns))
            .when(!arguments.is_empty(), "parameters", Value::Array(listed))
            .when(typed, "param_doc_types", Value::Object(documented))
            .opt_value("return_doc_type", self.doc_type(&doc, "return", at, &scope))
            .opt_value("line", article.line().map(Value::from))
            .apply(symbol)
    }

    /// The parameter an argument gives: variadic, else by reference, else positional.
    fn param(&self, argument: Argument<'_>, scope: &Scope) -> Param {
        let variadic = argument.shows("...");
        Param {
            name: argument.name().to_string(),
            kind: match (variadic, argument.shows("&")) {
                (true, _) => ParamKind::Variadic,
                (_, true) => ParamKind::ByRef,
                _ => ParamKind::Positional,
            },
            ty: self.native(argument.ty(), scope),
            optional: argument.optional() || variadic,
            default: argument.default(),
        }
    }

    /// An argument as a callable's `parameters` entry: its name, its position, and each of its
    /// flags that holds.
    fn argument(&self, argument: Argument<'_>) -> Value {
        let nullable = Self::nullable(&self.native(argument.ty(), &Scope::default()));
        let flags = [
            ("type_nullable", nullable),
            ("optional", argument.optional()),
            ("variadic", argument.shows("...")),
            ("byRef", argument.shows("&")),
        ];
        let held = flags.into_iter().filter(|(_, on)| *on);
        let held = held.map(|(key, _)| (key.to_string(), Value::Bool(true)));
        let name = ("name".to_string(), Value::from(argument.name()));
        let position = ("position".to_string(), Value::from(argument.at));
        Value::Object([name, position].into_iter().chain(held).collect())
    }

    /// The native type a page shows, fully qualified, nullable when it is `?` marked or has a
    /// `null` member. An empty type is none.
    fn native(&self, text: Option<&str>, scope: &Scope) -> Option<TypeRef> {
        let text = text.filter(|t| !t.is_empty())?;
        let null = text.split('|').any(|p| p.eq_ignore_ascii_case("null"));
        let nullable = text.starts_with('?') || null;
        Some(self.types.parse(text, None, Some(nullable), scope))
    }

    /// The type a summary's tag gives, written in the namespace of `owner`, as `ext` holds it. A
    /// `$variable` in place of a type gives none.
    fn doc_type(&self, doc: &Doc, tag: &str, owner: &str, scope: &Scope) -> Option<Value> {
        let ty = doc.first(tag).filter(|ty| !ty.starts_with('$'))?;
        let ns = Some(Types::namespace(owner));
        Some(self.json(self.types.parse(ty, ns, None, scope)))
    }

    /// A type as `ext` holds it.
    fn json(&self, ty: TypeRef) -> Value {
        serde_json::to_value(ty).unwrap_or(Value::Null)
    }

    /// The symbols of a class of the XML: the class, then each member it declares itself.
    fn declared(&self, class: Declaration<'_>) -> Vec<Symbol> {
        let (fq, node) = (class.full_name(), class.node);
        let ns = Types::namespace(&fq);
        let doc = node.doc();
        let type_params = doc.type_params(&self.types, ns);
        let scope = Scope::of(&type_params);
        let model = Self::kind(class.kind());
        let parents = ["extends", "implements"].into_iter();
        let parents = parents.flat_map(|relation| node.all(relation).map(move |e| (relation, e)));
        let parse = |text| self.types.parse(text, Some(ns), Some(false), &scope);
        let supertypes = parents.map(|(relation, parent)| Supertype {
            relation: relation.into(),
            ty: parse(parent.text()),
        });
        let abstracted = model == Kind::Class && node.flag("abstract");
        let symbol = Symbol {
            visibility: Visibility::Public,
            modifiers: Self::modifiers(&[(abstracted, "abstract"), (node.flag("final"), "final")]),
            location: class.location(node),
            type_params,
            supertypes: supertypes.collect(),
            ..doc.apply(false, Symbol::new(&fq, model, class.short()))
        };
        let own = node.children().iter();
        let own = own.filter(|member| member.child("inherited_from").is_none());
        let members = own.filter_map(|member| match member.name() {
            "method" => Some(self.signed(class, member, Some((&fq, &scope)))),
            "property" | "constant" => Some(self.valued(class, member, Some((&fq, &scope)))),
            _ => None,
        });
        once(symbol).chain(members).collect()
    }

    /// A method of the class `owner` of the XML, with the type parameters of the class, or else
    /// a public namespace-level function with the id `name()`. Its return is its `@return` type.
    fn signed(&self, decl: Declaration<'_>, node: &Xml, owner: Option<(&str, &Scope)>) -> Symbol {
        let full = decl.full_name();
        let (id, kind, name) = match owner {
            Some((fq, _)) => {
                let name = node.child_text("name");
                let constructor = name == "__construct";
                let kind = [Kind::Method, Kind::Constructor][usize::from(constructor)];
                (format!("{fq}::{name}()"), kind, name.to_string())
            }
            None => (format!("{full}()"), Kind::Function, decl.short()),
        };
        let ns = Types::namespace(owner.map_or(full.as_str(), |(fq, _)| fq));
        let doc = node.doc();
        let type_params = doc.type_params(&self.types, ns);
        let outer = owner.map(|(_, scope)| scope.clone()).unwrap_or_default();
        let scope = Scope::of(&type_params).joined(&outer);
        let parse = |text: &str| self.types.parse(text, Some(ns), None, &scope);
        let params = node.all("argument").map(|arg| Param {
            name: arg.child_text("name").to_string(),
            kind: match arg.flag("by_reference") {
                true => ParamKind::ByRef,
                false => ParamKind::Positional,
            },
            ty: arg.child("type").map(|ty| parse(ty.text())),
            optional: arg.value("default").is_some(),
            default: arg.value("default"),
        });
        let visibility = owner.map_or("public", |_| node.attr("visibility"));
        Symbol {
            parent: owner.map(|(fq, _)| fq.to_string()),
            visibility: Self::visibility(visibility),
            modifiers: Self::modifiers(&["static", "abstract", "final"].map(|w| (node.flag(w), w))),
            location: decl.location(node),
            signature: Some(Signature {
                params: params.collect(),
                returns: doc.any("return").map(parse),
                throws: doc.throws(&self.types, ns, &scope),
            }),
            type_params,
            ..doc.apply(false, Symbol::new(id, kind, name))
        }
    }

    /// A property, typed by its `@var` tag, or a constant of the class `owner` of the XML, or
    /// else a public namespace-level constant.
    fn valued(&self, decl: Declaration<'_>, node: &Xml, owner: Option<(&str, &Scope)>) -> Symbol {
        let property = node.name() == "property";
        let name = node.child_text("name");
        let sigil = if property { "$" } else { "" };
        let (id, short, visibility) = match owner {
            Some((fq, _)) => (
                format!("{fq}::{sigil}{name}"),
                name.into(),
                node.attr("visibility"),
            ),
            None => (decl.full_name(), decl.short(), "public"),
        };
        let doc = node.doc();
        let ty = owner.filter(|_| property).and_then(|(fq, scope)| {
            let ns = Some(Types::namespace(fq));
            let parse = |t| self.types.parse(t, ns, None, scope);
            doc.first("var").map(parse)
        });
        let kind = [Kind::Constant, Kind::Property][usize::from(property)];
        Symbol {
            parent: owner.map(|(fq, _)| fq.to_string()),
            visibility: Self::visibility(visibility),
            location: decl.location(node),
            ty,
            value: node.value(if property { "default" } else { "value" }),
            ..doc.apply(false, Symbol::new(id, kind, short))
        }
    }

    /// The model kind of a class-like word.
    fn kind(word: &str) -> Kind {
        match word {
            "interface" => Kind::Interface,
            "trait" => Kind::Trait,
            "enum" => Kind::Enum,
            _ => Kind::Class,
        }
    }

    /// The model visibility of a PHP word; unknown for any other word.
    fn visibility(word: &str) -> Visibility {
        match word {
            "public" => Visibility::Public,
            "protected" => Visibility::Protected,
            "private" => Visibility::Private,
            _ => Visibility::Unknown,
        }
    }

    /// The modifiers whose condition holds, in order.
    fn modifiers(conditions: &[(bool, &str)]) -> Vec<String> {
        let held = conditions.iter().filter(|(on, _)| *on);
        held.map(|(_, word)| word.to_string()).collect()
    }

    /// The entries with each flag that holds set under its word.
    fn flagged(ext: Ext, flags: &[(bool, &str)]) -> Ext {
        let flags = flags.iter();
        flags.fold(ext, |ext, (on, word)| ext.flag(word, *on))
    }

    /// Whether a type is nullable.
    fn nullable(ty: &Option<TypeRef>) -> bool {
        ty.as_ref().is_some_and(|t| t.nullable == Some(true))
    }

    /// A summary as a docblock, as `ext` keeps it.
    fn comment(summary: Option<&str>) -> Option<String> {
        summary.map(|s| format!("/** {s} */"))
    }

    /// A default or constant value as PHP source text: `null` and the booleans (which
    /// phpDocumentor writes as `\null`), a number, the value of an integer expression such as
    /// `101 + 5`, or else the text quoted. A float JSON cannot hold is `null`.
    fn literal(src: &str) -> String {
        let keyword = src.trim_start_matches('\\');
        let float = src.parse::<f64>().map(serde_json::Number::from_f64);
        match (keyword, src.parse::<i64>(), float, Self::sum(src)) {
            ("null" | "true" | "false", ..) => keyword.to_string(),
            (_, Ok(n), ..) => n.to_string(),
            (_, _, Ok(f), _) => f.map_or("null".into(), |n| n.to_string()),
            (.., Some(n)) => n.to_string(),
            _ => format!("'{}'", src.replace('\\', "\\\\").replace('\'', "\\'")),
        }
    }

    /// The value of an integer expression of `+`, `-` and `*`, with `*` binding tighter and the
    /// rest left associative. A bare number, any other character, or an overflow gives none.
    fn sum(src: &str) -> Option<i64> {
        let spaced = src.chars().map(|c| match c {
            '+' | '-' | '*' => format!(" {c} "),
            c => c.to_string(),
        });
        let spaced: String = spaced.collect();
        let tokens: Vec<&str> = spaced.split_whitespace().collect();
        let (first, rest) = tokens.split_first().filter(|(_, rest)| !rest.is_empty())?;
        let start: (i64, i64, i64) = (0, 1, first.parse().ok()?);
        let terms = rest.chunks(2).try_fold(start, |(total, sign, term), pair| {
            let n: i64 = pair.get(1)?.parse().ok()?;
            match pair[0] {
                "*" => Some((total, sign, term.checked_mul(n)?)),
                op @ ("+" | "-") => {
                    let total = total.checked_add(sign.checked_mul(term)?)?;
                    Some((total, if op == "+" { 1 } else { -1 }, n))
                }
                _ => None,
            }
        });
        let (total, sign, term) = terms?;
        total.checked_add(sign.checked_mul(term)?)
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
