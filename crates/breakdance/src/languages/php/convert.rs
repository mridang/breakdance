//! Builds the PHP snapshot from the HTML pages. A class is kept once per name, the first one, and
//! gives its own symbol and its members'; the namespace-level functions follow. Ids are names
//! only, as PHP has no overloading: `Ns\Cls`, `Ns\f()`, `Ns\Cls::m()`, `Ns\Cls::$p` and
//! `Ns\Cls::K`, in the case the page shows. Comparing ids is left to the language's pairing key,
//! which reads class, function and method names without case. A type naming a template parameter
//! in reach (the member's own, then its class's) is marked as one, and the HTML symbols keep in
//! `ext` what the page shows beyond the model.

use super::doc::Doc;
use super::parsers::phpdocumentor::page::{Argument, Article, Page};
use super::types::Types;
use crate::base::convert::{Ext, Scope, SnapshotBuilder};
use crate::model::{
    Kind, Location, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype, Symbol, TypeRef,
    Unresolved, Visibility,
};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::iter::once;

/// Items paired with their position in the original list.
type Indexed<T> = Vec<(usize, T)>;

/// One conversion: the type reader the kept classes' names make.
pub(crate) struct Conversion {
    /// Reads type text against the kept classes.
    types: Types,
}

impl Conversion {
    /// What the HTML pages leave out, noted after every other note.
    const HTML_NOTE: &str = "phpDocumentor HTML omits @internal elements and attributes, and \
        shows a docblock type as a native one; traits are not read from HTML; a function's \
        `mixed` return is read as undeclared";

    /// The snapshot of the HTML pages: their classes, then the functions of their file pages.
    pub(crate) fn pages(pages: &[Page]) -> Snapshot {
        let (classes, files): (Vec<&Page>, Vec<&Page>) =
            pages.iter().partition(|page| page.kind().is_some());
        let (kept, repeated) = Self::unique(classes, |page| page.name().unwrap_or_default());
        let conversion = Self::new(kept.iter().filter_map(|page| page.name()).collect());
        let functions = files.iter().flat_map(|page| page.functions());
        let mut functions: Vec<Symbol> = functions
            .map(|f| conversion.callable(f, &Scope::default()))
            .collect();
        functions.sort_by_key(|function| function.location.is_none());
        let (functions, _) = Self::unique(functions, |function| function.id.clone());
        let constants = files.iter().flat_map(|page| page.constants());
        let constants: Vec<Symbol> = constants
            .map(|c| conversion.namespace_constant(c))
            .collect();
        let (constants, _) = Self::unique(constants, |constant| constant.id.clone());
        let named = |constant: &Symbol| {
            let class = |page: &&Page| page.name().unwrap_or_default();
            kept.iter()
                .any(|page| class(&page).eq_ignore_ascii_case(&constant.id))
        };
        let (shadowed, constants): (Vec<Symbol>, Vec<Symbol>) =
            constants.into_iter().partition(named);
        let shadowed = shadowed.into_iter().map(|constant| Unresolved {
            symbol: Some(constant.id),
            reason: "namespace constant shares its name with a class and is not compared".into(),
        });
        let symbols = kept.iter().flat_map(|page| conversion.class(page));
        let symbols = symbols.chain(functions).chain(constants);
        let dropped = repeated.into_iter().map(|page| Unresolved {
            symbol: page.name(),
            reason: "duplicate class entry in the dump ignored".into(),
        });
        let snapshot = conversion.snapshot(symbols, dropped.chain(shadowed));
        let notes = snapshot.unresolved.into_iter();
        Snapshot {
            unresolved: notes.chain(Self::note(Self::HTML_NOTE)).collect(),
            ..snapshot
        }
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
        let (kept, later): (Indexed<T>, Indexed<T>) = (items.into_iter().enumerate())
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

    /// The phpDocumentor snapshot of the symbols and notes, sorted by id and by note, with every
    /// note kept.
    fn snapshot(
        &self,
        symbols: impl IntoIterator<Item = Symbol>,
        notes: impl IntoIterator<Item = Unresolved>,
    ) -> Snapshot {
        let source = SourceInfo {
            tool: "phpDocumentor".into(),
            tool_version: None,
            format_version: Some("phpdocumentor-html".into()),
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
            supertypes: self.supertypes(page, &scope),
            location: Self::location(page.file(), page.line()),
            ..doc.apply(false, Symbol::new(&name, model, Types::short(&name)))
        };
        let ext = Ext::new()
            .text_opt("file", page.file())
            .text_opt("docComment", Self::comment(page.summary()))
            .text_opt("backingType", page.backing_type())
            .text("kind", kind);
        let members = page.members().into_iter();
        let members = members.map(|member| match member.member_kind() {
            Some("method") => self.callable(member, &scope),
            _ => self.field(member, &name, &scope),
        });
        let class = Self::flagged(ext, &flags).apply(class);
        once(class).chain(members).collect()
    }

    /// The place a `found in` aside names, when it names a file.
    fn location(file: Option<&str>, line: Option<u64>) -> Option<Location> {
        let file = file
            .map(|f| f.trim_start_matches("./"))
            .filter(|f| !f.is_empty())?;
        Some(Location {
            file: file.to_string(),
            line: line.and_then(|line| u32::try_from(line).ok()),
            linked: false,
        })
    }

    /// The `ext` entries of a member article: its visibility, its summary as a docblock and its
    /// deprecated flag.
    fn member_ext(article: Article<'_>, visibility: Option<&str>) -> Ext {
        Ext::new()
            .text_opt("visibility", visibility)
            .text_opt("docComment", Self::comment(article.summary()))
            .flag("deprecated", article.deprecated())
    }

    /// The supertypes a class-like page's header lists, each a type the classes resolve against.
    fn supertypes(&self, page: &Page, scope: &Scope) -> Vec<Supertype> {
        let listed = page.supertypes().into_iter();
        let parse = |(relation, name): (&str, String)| Supertype {
            relation: relation.to_string(),
            ty: self.types.parse(&name, None, None, scope),
        };
        listed.map(parse).collect()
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
        let read_only = article.has_modifier("read-only");
        let flags: Vec<(bool, &str)> = words
            .iter()
            .map(|w| (article.has_word(w) || (*w == "readonly" && read_only), *w))
            .collect();
        let default = article
            .signature("default")
            .or_else(|| article.case_value());
        let shown = article
            .signature("type")
            .filter(|ty| constant || *ty != "mixed");
        let ty = self.native(shown, scope);
        let doc = Doc::summary(article.summary());
        let symbol = Symbol {
            parent: Some(class.to_string()),
            visibility: Self::visibility(article.visibility()),
            modifiers: Self::modifiers(&flags),
            value: default.or(constant.then_some("")).map(Self::literal),
            ty: ty.clone(),
            location: Self::location(article.found_file(), article.line()),
            ..doc.apply(article.deprecated(), Symbol::new(id, kind, name))
        };
        let ext = Self::member_ext(article, Some(article.visibility()));
        Self::flagged(ext, &flags)
            .flag("type_nullable", Self::nullable(&ty))
            .flag("has_default", !constant && default.is_some())
            .opt_value("doc_type", self.doc_type(&doc, "var", class, scope))
            .apply(symbol)
    }

    /// A namespace-level constant of a file page: public, with its value.
    fn namespace_constant(&self, article: Article<'_>) -> Symbol {
        let name = article.qualified().unwrap_or_default();
        let doc = Doc::summary(article.summary());
        let value = article.signature("default").unwrap_or("");
        let symbol = Symbol {
            visibility: Visibility::Public,
            value: Some(Self::literal(value)),
            location: Self::location(article.found_file(), article.line()),
            ..doc.apply(
                article.deprecated(),
                Symbol::new(&name, Kind::Constant, Types::short(&name)),
            )
        };
        Self::member_ext(article, Some("public")).apply(symbol)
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
        let id = id.unwrap_or(format!("{name}()"));
        let base = Symbol::new(id, kind, Types::short(&name));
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
            location: Self::location(article.found_file(), article.line()),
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
            .flag("returns_by_ref", article.returns_by_ref())
            .flag("no_named_arguments", article.has_tag("no-named-arguments"))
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
    /// `101 + 5`, or else the text quoted. Text already in quotes is kept as written. A float JSON cannot hold is `null`.
    fn literal(src: &str) -> String {
        let quoted = |q: char| src.len() >= 2 && src.starts_with(q) && src.ends_with(q);
        if quoted('\'') || quoted('"') {
            return src.to_string();
        }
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
