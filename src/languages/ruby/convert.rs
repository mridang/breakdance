//! Converts the Ruby input, YARD's objects, into model snapshots: names, types, signatures and the
//! extension fields each symbol keeps. The conversion runs as a few phases, each a plain step over
//! the symbols built so far. The class and module records and the constants come first, then the
//! methods and the attributes, which replace any symbol with the same id, then the aliases in the
//! order they were written, then the nesting and internal marks, and last the snapshot's order.
//! Events that share an id are grouped in their original order before they are folded.

use super::ext::{Ext, yard_method_ext};
use super::model::{Access, Input, RbSig, Scope, Tag};
use super::signature::{YardParam, classify, matching, split_top, strip_abs, yard_types};
use crate::base::html::{Entry, collapse_whitespace};
use crate::model::{
    Deprecation, Kind, Origin, Param, ParamKind, SCHEMA_VERSION, Signature, Snapshot, SourceInfo,
    Supertype, Symbol, TypeRef, Unresolved, Visibility,
};
use std::collections::{BTreeMap, BTreeSet};
use std::iter::{once, successors};

/// The format version every Ruby snapshot records: the YARD HTML pages.
const FORMAT_VERSION: &str = "1";

/// Core and standard-library names: a reference to one of them is builtin.
const BUILTINS: &[&str] = &[
    "String",
    "Integer",
    "Float",
    "Numeric",
    "Hash",
    "Array",
    "Symbol",
    "Proc",
    "Object",
    "BasicObject",
    "Class",
    "Module",
    "Range",
    "Regexp",
    "Set",
    "Struct",
    "Time",
    "Date",
    "IO",
    "File",
    "Dir",
    "Exception",
    "StandardError",
    "ArgumentError",
    "RuntimeError",
    "NilClass",
    "TrueClass",
    "FalseClass",
    "Comparable",
    "Enumerable",
    "Enumerator",
    "Method",
    "Rational",
    "Complex",
    "Kernel",
    "Thread",
    "Mutex",
    "Fiber",
    "Random",
    "Encoding",
    "StringIO",
    "URI",
    "Pathname",
    "Logger",
    "Tempfile",
    "Boolean",
    "bool",
    "void",
    "untyped",
    "nil",
    "self",
    "top",
    "bot",
    "any",
    "boolish",
    "instance",
    "class",
    "true",
    "false",
    "singleton",
];

/// Converts the input into a snapshot whose source is `tool`. `notes` are the facts the input
/// carries about itself, kept as unresolved entries.
pub(crate) fn snapshot_from(inp: Input, tool: String, notes: Vec<Unresolved>) -> Snapshot {
    let yard_version = inp.yard_version;
    let yards: Vec<&Entry<RbSig>> = inp.yard.iter().filter(|o| kept(o)).collect();
    let known: BTreeSet<String> = yards
        .iter()
        .map(|o| strip_abs(&o.path).to_string())
        .collect();
    let root = package_root(&known);
    let ctx = Ctx {
        known,
        root: root.clone(),
    };

    let named_items: Vec<(String, Named<'_>)> =
        yards.iter().copied().flat_map(named_parts).collect();
    let named: BTreeMap<String, Symbol> = grouped(named_items)
        .into_iter()
        .filter_map(|(key, parts)| {
            let sym = parts.into_iter().fold(None::<Symbol>, |acc, part| {
                Some(match part {
                    Named::Constant(s) => s,
                    Named::Namespace(o) => namespace(acc, &key, o, &ctx),
                })
            });
            sym.map(|s| (key, s))
        })
        .collect();

    let method_items: Vec<(String, MethodPart<'_>)> =
        yards.iter().copied().flat_map(method_parts).collect();
    let macc: BTreeMap<String, MAcc<'_>> = grouped(method_items)
        .into_iter()
        .filter_map(|(key, parts)| method_acc(&parts).map(|a| (key, a)))
        .collect();
    let attr_items: Vec<(String, AttrPart<'_>)> =
        yards.iter().copied().flat_map(attr_parts).collect();
    let aacc: BTreeMap<String, AAcc<'_>> = grouped(attr_items)
        .into_iter()
        .map(|(key, parts)| (key, attr_acc(&parts)))
        .collect();
    let aliases: Vec<Alias> = yards.iter().copied().flat_map(alias_list).collect();

    let syms = named
        .into_iter()
        .chain(
            macc.iter()
                .map(|(key, a)| (key.clone(), method_symbol(key, a, &ctx))),
        )
        .chain(
            aacc.iter()
                .map(|(key, a)| (key.clone(), attribute_symbol(key, a, &ctx))),
        )
        .collect::<BTreeMap<String, Symbol>>();
    let (syms, alias_notes) = aliases
        .into_iter()
        .fold((syms, Vec::<Unresolved>::new()), |(syms, notes), alias| {
            add_alias(syms, notes, &macc, alias)
        });
    let syms = propagate(syms);

    let symbols: Vec<Symbol> = syms.into_values().map(html_lacks).collect();
    let unresolved = stable_by_key(
        notes
            .into_iter()
            .chain(alias_notes)
            .map(|u| ((u.symbol.clone(), u.reason.clone()), u)),
    )
    .into_iter()
    .map(|(_, u)| u)
    .collect();
    Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "ruby".into(),
        package: root.unwrap_or_default(),
        source: SourceInfo {
            tool,
            tool_version: yard_version,
            format_version: Some(FORMAT_VERSION.into()),
        },
        symbols,
        unresolved,
    }
}

/// True for an object the conversion keeps: one with a path, that is not spec, test or vendor code.
fn kept(o: &Entry<RbSig>) -> bool {
    !o.path.is_empty() && !noisy(o.sig.file.as_deref().unwrap_or(""), &o.path)
}

/// The package root: the first segment every known id shares, when they all share one.
fn package_root(known: &BTreeSet<String>) -> Option<String> {
    let roots: BTreeSet<&str> = known.iter().filter_map(|k| k.split("::").next()).collect();
    if roots.len() == 1 {
        roots.into_iter().next().map(str::to_string)
    } else {
        None
    }
}

/// The type context of one conversion: the known type ids and the package root that type names are
/// resolved against.
struct Ctx {
    /// The ids of the namespaces and constants the input defines.
    known: BTreeSet<String>,
    /// The package root that names without a known id are attributed to.
    root: Option<String>,
}

impl Ctx {
    /// The known id a name refers to from the scope `scope`, searching the enclosing namespaces
    /// from the innermost outwards. A name with a leading `::` is absolute.
    fn resolve(&self, name: &str, scope: &str) -> Option<String> {
        let n = name.trim();
        if let Some(abs) = n.strip_prefix("::") {
            return self.known.contains(abs).then(|| abs.to_string());
        }
        successors(Some(scope), |&sc: &&str| {
            (!sc.is_empty()).then(|| parent_scope(sc))
        })
        .map(|sc| {
            if sc.is_empty() {
                n.to_string()
            } else {
                format!("{sc}::{n}")
            }
        })
        .find(|cand| self.known.contains(cand))
    }

    /// Classifies a base name (no brackets) written in the scope `scope`.
    fn base_origin(&self, base: &str, scope: &str) -> (Origin, Option<String>) {
        let b = base.trim();
        let first = b.chars().next().unwrap_or(' ');
        if matches!(first, ':' if !b.starts_with("::"))
            || matches!(first, '"' | '\'' | '^' | '{' | '[' | '`')
            || first.is_ascii_digit()
            || first == '-'
        {
            return (Origin::Builtin, None);
        }
        if let Some(t) = self.resolve(b, scope) {
            return (Origin::Internal, Some(t));
        }
        let s = strip_abs(b);
        if BUILTINS.contains(&s) || s.starts_with('_') {
            return (Origin::Builtin, None);
        }
        let head = s.split("::").next().unwrap_or(s);
        let scope_head = scope.split("::").next().unwrap_or(scope);
        let own_root = self.root.as_deref();
        if own_root == Some(head) || (!b.starts_with("::") && own_root == Some(scope_head)) {
            return (Origin::Internal, None);
        }
        if b.starts_with("::") && own_root.is_some() {
            return (Origin::External, None);
        }
        (Origin::Unknown, None)
    }

    /// Builds a `TypeRef` from the type text `s`, in the scope of the owning type `scope`. A union
    /// is built from its members, and a `(...)` group is unwrapped.
    fn ty(&self, s: &str, scope: &str) -> TypeRef {
        let text = collapse_whitespace(s);
        let parts = split_top(&text, '|');
        if parts.len() > 1 {
            return self.union_type(text, &parts, scope);
        }
        let (core, nullable) = strip_nullable(&text);
        if core.starts_with('(') && matching(core, 0) == Some(core.len() - 1) {
            let inner = self.ty(&core[1..core.len() - 1], scope);
            return TypeRef {
                nullable: nullable.or(inner.nullable),
                text,
                ..inner
            };
        }
        let (base, args) = self.split_args(core, scope);
        let (origin, target) = self.base_origin(base, scope);
        let nullable = if base == "nil" {
            Some(true)
        } else if nullable.is_none()
            && (base == "bool"
                || (base != "Boolean"
                    && base
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_uppercase() || c == ':')))
        {
            Some(false)
        } else {
            nullable
        };
        TypeRef {
            text,
            origin,
            target,
            args,
            nullable,
        }
    }

    /// Splits a generic type such as `Array[String]` into its base name and its type arguments. A
    /// text with no arguments is its own base.
    fn split_args<'t>(&self, core: &'t str, scope: &str) -> (&'t str, Vec<TypeRef>) {
        match core.find('[') {
            Some(i)
                if i > 0
                    && core.ends_with(']')
                    && !core.starts_with('{')
                    && !core.starts_with('^') =>
            {
                let args = split_top(&core[i + 1..core.len() - 1], ',')
                    .iter()
                    .map(|a| self.ty(a, scope))
                    .collect();
                (&core[..i], args)
            }
            _ => (core, vec![]),
        }
    }

    /// Builds the reference for the union `text`, whose top-level members are `parts`, in the scope
    /// `scope`. Its origin is the most specific origin of its members.
    fn union_type(&self, text: String, parts: &[String], scope: &str) -> TypeRef {
        let subs: Vec<TypeRef> = parts.iter().map(|p| self.ty(p, scope)).collect();
        let nullable = subs.iter().any(|t| t.nullable == Some(true));
        let rest: Vec<&TypeRef> = subs
            .iter()
            .filter(|t| t.origin != Origin::Builtin)
            .collect();
        let origin = if rest.is_empty() {
            Origin::Builtin
        } else if rest.iter().any(|t| t.origin == Origin::Internal) {
            Origin::Internal
        } else if rest.iter().all(|t| t.origin == Origin::TypeParam) {
            Origin::TypeParam
        } else {
            Origin::Unknown
        };
        TypeRef {
            text,
            origin,
            target: None,
            args: vec![],
            nullable: Some(nullable),
        }
    }
}

/// The parent scope of a qualified name: everything before its last `::`, or nothing.
fn parent_scope(sc: &str) -> &str {
    sc.rfind("::").map_or("", |i| &sc[..i])
}

/// Splits a `?` suffix off a type text. A nullable text is nullable; a text that starts with `^` is
/// a proc and keeps its `?`.
fn strip_nullable(text: &str) -> (&str, Option<bool>) {
    if text.len() > 1 && text.ends_with('?') && !text.starts_with('^') {
        (&text[..text.len() - 1], Some(true))
    } else {
        (text, None)
    }
}

/// Maps a YARD visibility word to the model visibility.
fn vis(s: Option<&str>) -> Visibility {
    match s {
        Some("public") => Visibility::Public,
        Some("protected") => Visibility::Protected,
        Some("private") => Visibility::Private,
        _ => Visibility::Unknown,
    }
}

/// True for spec, test and vendor files, and for the RSpec and Minitest namespaces.
fn noisy(file: &str, name: &str) -> bool {
    let f = file.trim_start_matches("./");
    [
        "spec",
        "test",
        "vendor",
        "sig/spec",
        "sig/test",
        "sig/vendor",
    ]
    .iter()
    .any(|d| f.starts_with(&format!("{d}/")) || f.contains(&format!("/{d}/")))
        || matches!(
            strip_abs(name).split("::").next(),
            Some("RSpec" | "Minitest")
        )
}

/// True when the docstring carries `:nodoc:`, or a tag marks the symbol private.
fn is_internal(doc: &str, tags: &[Tag]) -> bool {
    doc.contains(":nodoc:")
        || tags.iter().any(|t| {
            let n = t.tag.as_deref();
            n == Some("private")
                || (n == Some("api") && t.text.as_deref().map(str::trim) == Some("private"))
        })
}

/// The docstring without the `:nodoc:` marks, or none when nothing is left.
fn clean_doc(doc: &str) -> Option<String> {
    let d = doc.replace(":nodoc:", "");
    let d = d.trim();
    (!d.is_empty()).then(|| d.to_string())
}

/// The deprecation record from a `@deprecated` tag or a deprecated flag, or none.
fn deprecation(deprecated: bool, tags: &[Tag]) -> Option<Deprecation> {
    let tag = tags.iter().find(|t| t.tag.as_deref() == Some("deprecated"));
    if !deprecated && tag.is_none() {
        return None;
    }
    let message = tag
        .and_then(|t| t.text.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    Some(Deprecation {
        message: message.map(String::from),
        since: None,
        for_removal: false,
    })
}

/// The YARD tags that have no model slot, kept as `@tag text` annotations. A tag equal to the one
/// before it is kept once.
fn tag_annotations(tags: &[Tag]) -> Vec<String> {
    /// The tags that have a model slot of their own, and so are not annotations.
    const MAPPED: &[&str] = &[
        "param",
        "return",
        "raise",
        "deprecated",
        "example",
        "option",
        "yieldparam",
        "yieldreturn",
    ];
    let all: Vec<String> = tags
        .iter()
        .filter(|t| !MAPPED.contains(&t.tag.as_deref().unwrap_or("")))
        .map(|t| {
            collapse_whitespace(&format!(
                "@{} {}",
                t.tag.as_deref().unwrap_or(""),
                t.text.as_deref().unwrap_or("")
            ))
        })
        .collect();
    all.chunk_by(|a, b| a == b)
        .map(|run| run[0].clone())
        .collect()
}

/// The first tag named `tag`, optionally for the parameter `name`.
fn find_tag<'a>(tags: &'a [Tag], tag: &str, name: Option<&str>) -> Option<&'a Tag> {
    tags.iter().find(|t| {
        t.tag.as_deref() == Some(tag)
            && name.is_none_or(|n| {
                t.name.as_deref().map(|x| x.trim_start_matches(['*', '&'])) == Some(n)
            })
    })
}

/// The YARD types of the tag `tag` (for `name`), in RBS spelling, or none when it has none.
fn yard_type_of(tags: &[Tag], tag: &str, name: Option<&str>) -> Option<String> {
    let t = find_tag(tags, tag, name)?;
    let ty = t.types.as_ref().filter(|v| !v.is_empty())?;
    Some(yard_types(ty))
}

/// The signature of the method `y` under the type `owner`, from its parameter and return tags, and
/// its raised types. A constructor has no return type.
fn signature_of(ctx: &Ctx, owner: &str, y: &Entry<RbSig>, ctor: bool) -> Signature {
    let ytags: &[Tag] = &y.sig.tags;
    let throws: Vec<TypeRef> = ytags
        .iter()
        .filter(|t| t.tag.as_deref() == Some("raise"))
        .flat_map(|t| t.types.clone().unwrap_or_default())
        .map(|t| ctx.ty(&yard_types(&[t]), owner))
        .collect();
    from_yard(ctx, owner, &classify(&y.sig.params), ytags, throws, ctor)
}

/// Builds the signature from YARD: parameter types from `@param`, the return type from `@return`
/// (none for a constructor).
fn from_yard(
    ctx: &Ctx,
    owner: &str,
    ycls: &[YardParam],
    ytags: &[Tag],
    throws: Vec<TypeRef>,
    ctor: bool,
) -> Signature {
    let params: Vec<Param> = ycls
        .iter()
        .map(|(n, k, d)| {
            let ty = if matches!(k, ParamKind::Block) {
                None
            } else {
                yard_type_of(ytags, "param", Some(n)).map(|t| ctx.ty(&t, owner))
            };
            Param {
                name: n.clone(),
                kind: *k,
                ty,
                optional: d.is_some()
                    || matches!(
                        k,
                        ParamKind::Variadic | ParamKind::KeywordVariadic | ParamKind::Block
                    ),
                default: d.clone(),
            }
        })
        .collect();
    let returns = if ctor {
        None
    } else {
        yard_type_of(ytags, "return", None).map(|t| ctx.ty(&t, owner))
    };
    Signature {
        params,
        returns,
        throws,
    }
}

/// The members of one kind a YARD object lists, in order.
fn of_kind<'a>(o: &'a Entry<RbSig>, kind: &'static str) -> impl Iterator<Item = &'a Entry<RbSig>> {
    o.members.iter().filter(move |e| e.kind == kind)
}

/// The separator between a type and a member in an id: `.` for a class member, `#` otherwise.
fn sep(stat: bool) -> &'static str {
    if stat { "." } else { "#" }
}

/// The items sorted by key, with items of equal keys kept in their original order. This is the
/// stable sort the snapshot needs, built from each key with the item's position.
fn stable_by_key<K: Ord, T>(items: impl IntoIterator<Item = (K, T)>) -> Vec<(K, T)> {
    items
        .into_iter()
        .enumerate()
        .map(|(at, (key, item))| ((key, at), item))
        .collect::<BTreeMap<_, _>>()
        .into_iter()
        .map(|((key, _), item)| (key, item))
        .collect()
}

/// The events of each key, in the order they happened, with the keys in order.
fn grouped<T: Clone>(items: Vec<(String, T)>) -> Vec<(String, Vec<T>)> {
    let ordered = stable_by_key(items);
    ordered
        .chunk_by(|a, b| a.0 == b.0)
        .map(|run| {
            (
                run[0].0.clone(),
                run.iter().map(|(_, t)| t.clone()).collect(),
            )
        })
        .collect()
}

/// Puts a symbol under its id, replacing any symbol already there.
fn put_symbol(syms: BTreeMap<String, Symbol>, id: String, sym: Symbol) -> BTreeMap<String, Symbol> {
    syms.into_iter().chain(once((id, sym))).collect()
}

/// Rebuilds a symbol with its extension map changed by `change`.
fn with_ext(sym: Symbol, change: impl FnOnce(Ext) -> Ext) -> Symbol {
    let ext = change(Ext::from_map(sym.ext)).into_map();
    Symbol { ext, ..sym }
}

/// Adds the supertype unless one with the same relation and target is already present, keeping the
/// first spelling seen.
fn with_supertype(list: Vec<Supertype>, relation: &str, ty: TypeRef) -> Vec<Supertype> {
    let key = ty
        .target
        .clone()
        .unwrap_or_else(|| strip_abs(&ty.text).to_string());
    let seen = list.iter().any(|s| {
        s.relation == relation
            && s.ty
                .target
                .clone()
                .unwrap_or_else(|| strip_abs(&s.ty.text).to_string())
                == key
    });
    if seen {
        list
    } else {
        list.into_iter()
            .chain(std::iter::once(Supertype {
                relation: relation.into(),
                ty,
            }))
            .collect()
    }
}

/// A step of the namespace phase: a class or module record, or a constant.
#[derive(Clone)]
enum Named<'a> {
    /// The class or module record the page of an object gives.
    Namespace(&'a Entry<RbSig>),
    /// A constant, already built as its symbol.
    Constant(Symbol),
}

/// The namespace steps of one YARD object: its own record, then each of its constants.
fn named_parts<'a>(o: &'a Entry<RbSig>) -> Vec<(String, Named<'a>)> {
    let id = strip_abs(&o.path);
    let constants = of_kind(o, "constant").map(|c| {
        let sym = constant_symbol(id, c);
        (sym.id.clone(), Named::Constant(sym))
    });
    once((id.to_string(), Named::Namespace(o)))
        .chain(constants)
        .collect()
}

/// Builds the constant `c` of the type `owner`: its visibility, value and docs.
fn constant_symbol(owner: &str, c: &Entry<RbSig>) -> Symbol {
    let word = c.sig.visibility.map(Access::word);
    let cd = c.docs.clone().unwrap_or_default();
    let symbol = Symbol {
        visibility: vis(word),
        value: c.sig.value.clone(),
        docs: clean_doc(&cd),
        internal: cd.contains(":nodoc:"),
        ..Symbol::new(format!("{owner}::{}", c.name), Kind::Constant, &c.name)
    };
    with_ext(symbol, |e| {
        word.into_iter().fold(e, |e, v| e.set_text("visibility", v))
    })
}

/// Reads a class or module record into its namespace symbol `id`: its kind, docs, tags, file,
/// supertypes and raw fields. `prev` is the symbol already under the id, when there is one.
fn namespace(prev: Option<Symbol>, id: &str, o: &Entry<RbSig>, ctx: &Ctx) -> Symbol {
    let kind = if o.kind == "module" {
        Kind::Mixin
    } else {
        Kind::Class
    };
    let doc = o.docs.clone().unwrap_or_default();
    let tags = &o.sig.tags;
    let s = prev.unwrap_or_else(|| Symbol::new(id, kind, id.rsplit("::").next().unwrap_or(id)));
    let (superclass, includes) = o.bases.split_at(usize::from(o.sig.inherits));
    let superclass_rel = superclass
        .first()
        .filter(|sc| sc.as_str() != "Object" && !sc.is_empty())
        .map(|sc| ("extends", ctx.ty(sc, id)));
    let supertypes = superclass_rel
        .into_iter()
        .chain(includes.iter().map(|m| ("includes", ctx.ty(m, id))))
        .chain(o.sig.extends.iter().map(|m| ("extends", ctx.ty(m, id))))
        .fold(s.supertypes, |list, (rel, ty)| {
            with_supertype(list, rel, ty)
        });
    let ext = Ext::from_map(s.ext)
        .set_examples(tags)
        .set_text("kind", &o.kind);
    let ext = superclass
        .first()
        .into_iter()
        .fold(ext, |e, sc| e.set_text("superclass", sc))
        .set_tags(tags);
    let ext = o.sig.file.iter().fold(ext, |e, f| e.keep_text("file", f));
    let ext = o
        .sig
        .line
        .into_iter()
        .fold(ext, |e, l| e.keep_number("line", l));
    Symbol {
        kind,
        visibility: Visibility::Public,
        docs: s.docs.or_else(|| clean_doc(&doc)),
        internal: s.internal || is_internal(&doc, tags),
        deprecated: s.deprecated.or_else(|| deprecation(false, tags)),
        annotations: tag_annotations(tags)
            .into_iter()
            .fold(s.annotations, with_annotation),
        supertypes,
        ext: ext.into_map(),
        ..s
    }
}

/// Adds an annotation unless it is already listed.
fn with_annotation(list: Vec<String>, annotation: String) -> Vec<String> {
    if list.contains(&annotation) {
        list
    } else {
        list.into_iter()
            .chain(std::iter::once(annotation))
            .collect()
    }
}

/// The attribute and accessor records of one YARD object: its `attribute` members, then the reader
/// and writer methods the `attr_*` declarations create.
#[derive(Clone)]
enum AttrPart<'a> {
    /// An attribute the page lists, with its scope and whether it has a reader and a writer.
    Property {
        /// The type the attribute belongs to.
        owner: String,
        /// The attribute's name.
        name: String,
        /// Whether the attribute is a class attribute.
        stat: bool,
        /// Whether the attribute has a reader.
        read: bool,
        /// Whether the attribute has a writer.
        write: bool,
        /// Whether the attribute belongs to the class or the instances.
        scope: Scope,
    },
    /// A reader or writer method an `attr_*` declaration creates.
    Accessor {
        /// The type the accessor belongs to.
        owner: String,
        /// The attribute's name, without a writer's `=`.
        name: String,
        /// Whether the accessor is a class method.
        stat: bool,
        /// Whether the accessor is the writer, named with `=`.
        writer: bool,
        /// The method entry the page gives the accessor.
        method: &'a Entry<RbSig>,
    },
}

/// The attribute steps of one YARD object, keyed by the attribute's id.
fn attr_parts<'a>(o: &'a Entry<RbSig>) -> Vec<(String, AttrPart<'a>)> {
    let id = strip_abs(&o.path);
    let properties = of_kind(o, "attribute").map(|a| {
        let stat = a.sig.scope == Scope::Class;
        let part = AttrPart::Property {
            owner: id.to_string(),
            name: a.name.clone(),
            stat,
            read: a.sig.read,
            write: a.sig.write,
            scope: a.sig.scope,
        };
        (format!("{id}{}{}", sep(stat), a.name), part)
    });
    let accessors = of_kind(o, "method").filter(|mt| mt.sig.accessor).map(|mt| {
        let stat = mt.sig.scope == Scope::Class;
        let writer = mt.name.ends_with('=');
        let base = mt.name.trim_end_matches('=').to_string();
        let key = format!("{id}{}{base}", sep(stat));
        let part = AttrPart::Accessor {
            owner: id.to_string(),
            name: base,
            stat,
            writer,
            method: mt,
        };
        (key, part)
    });
    properties.chain(accessors).collect()
}

/// An attribute under construction: its reader and writer, the YARD methods behind them and the raw
/// fields it keeps.
#[derive(Default)]
struct AAcc<'a> {
    /// The type the attribute belongs to.
    owner: String,
    /// The attribute's name.
    name: String,
    /// Whether the attribute is a class attribute.
    stat: bool,
    /// Whether the attribute has a reader.
    read: bool,
    /// Whether the attribute has a writer.
    write: bool,
    /// The scope the attribute's own entry records, when one does.
    scope: Option<Scope>,
    /// Whether an attribute entry says it has a reader.
    fields_read: bool,
    /// Whether an attribute entry says it has a writer.
    fields_write: bool,
    /// The accessor methods behind the attribute, in order.
    methods: Vec<&'a Entry<RbSig>>,
}

/// Folds the steps of one attribute into its record. The owner, name and class flag come from the
/// last step; the reader and writer flags and the methods accumulate.
fn attr_acc<'a>(parts: &[AttrPart<'a>]) -> AAcc<'a> {
    parts.iter().fold(AAcc::default(), |acc, part| match part {
        AttrPart::Accessor {
            owner,
            name,
            stat,
            writer,
            method,
        } => AAcc {
            owner: owner.clone(),
            name: name.clone(),
            stat: *stat,
            read: acc.read || !*writer,
            write: acc.write || *writer,
            methods: acc
                .methods
                .into_iter()
                .chain(std::iter::once(*method))
                .collect(),
            ..acc
        },
        AttrPart::Property {
            owner,
            name,
            stat,
            read,
            write,
            scope,
        } => AAcc {
            owner: owner.clone(),
            name: name.clone(),
            stat: *stat,
            read: acc.read || *read,
            write: acc.write || *write,
            scope: Some(*scope),
            fields_read: acc.fields_read || *read,
            fields_write: acc.fields_write || *write,
            ..acc
        },
    })
}

/// The reader and the writer among an attribute's methods: the first method without a `=` and the
/// first with one.
fn readers<'a>(a: &AAcc<'a>) -> [Option<&'a Entry<RbSig>>; 2] {
    [
        a.methods.iter().copied().find(|mt| !mt.name.ends_with('=')),
        a.methods.iter().copied().find(|mt| mt.name.ends_with('=')),
    ]
}

/// Builds the property symbol `key` from its accessors: modifiers, visibility, type, docs and raw
/// fields.
fn attribute_symbol(key: &str, a: &AAcc<'_>, ctx: &Ctx) -> Symbol {
    let [reader, writer] = readers(a);
    let yv = a
        .methods
        .iter()
        .find_map(|mt| mt.sig.visibility)
        .map(Access::word);
    let ty = reader
        .and_then(|mt| yard_type_of(&mt.sig.tags, "return", None))
        .or_else(|| writer.and_then(|mt| yard_type_of(&mt.sig.tags, "param", None)));
    let modifiers: Vec<String> = a
        .stat
        .then(|| "static".to_string())
        .into_iter()
        .chain((a.read && !a.write).then(|| "readonly".to_string()))
        .chain((a.write && !a.read).then(|| "writeonly".to_string()))
        .collect();
    let symbol = Symbol {
        parent: Some(a.owner.clone()),
        modifiers,
        visibility: vis(yv.or(Some("public"))),
        ty: ty.map(|t| ctx.ty(&t, &a.owner)),
        ..Symbol::new(key, Kind::Property, &a.name)
    };
    let symbol = with_ext(symbol, |e| attribute_ext(e, a, reader, writer));
    let accessors = || [reader, writer].into_iter().flatten();
    Symbol {
        docs: accessors().fold(None::<String>, |docs, mt| {
            docs.or_else(|| clean_doc(&docs_of(mt)))
        }),
        internal: accessors().any(|mt| is_internal(&docs_of(mt), &mt.sig.tags)),
        deprecated: accessors().fold(None::<Deprecation>, |found, mt| {
            found.or_else(|| deprecation(mt.sig.deprecated, &mt.sig.tags))
        }),
        ..symbol
    }
}

/// The extension fields of an attribute: its scope and flags, the raw fields of each accessor, and
/// the file of its reader and writer when they have none yet.
fn attribute_ext(
    e: Ext,
    a: &AAcc<'_>,
    reader: Option<&Entry<RbSig>>,
    writer: Option<&Entry<RbSig>>,
) -> Ext {
    let e = a
        .scope
        .into_iter()
        .fold(e, |e, s| e.add_text("scope", s.word()));
    let e = if a.fields_read { e.add_flag("read") } else { e };
    let e = if a.fields_write {
        e.add_flag("write")
    } else {
        e
    };
    let e = a.methods.iter().fold(e, |e, mt| yard_method_ext(e, mt));
    [reader, writer]
        .into_iter()
        .flatten()
        .filter_map(|mt| mt.sig.file.as_ref())
        .fold(e, |e, f| e.keep_text("file", f))
}

/// The docstring of a method entry as it is, or nothing when it has none.
fn docs_of(mt: &Entry<RbSig>) -> String {
    mt.docs.clone().unwrap_or_default()
}

/// A method step: the entry of one method under its id, which is also a method's alias when `name`
/// is the alias.
#[derive(Clone)]
struct MethodPart<'a> {
    /// The type the method belongs to.
    owner: String,
    /// The name the method is listed under: its own, or an alias.
    name: String,
    /// Whether the method is a class method.
    stat: bool,
    /// The method entry the page gives.
    yard: &'a Entry<RbSig>,
}

/// The method steps of one YARD object, keyed by the method's id: each method under its own name
/// and under every alias it lists, in that order.
fn method_parts<'a>(o: &'a Entry<RbSig>) -> Vec<(String, MethodPart<'a>)> {
    let id = strip_abs(&o.path);
    of_kind(o, "method")
        .filter(|mt| !mt.sig.accessor)
        .flat_map(move |mt| {
            let stat = mt.sig.scope == Scope::Class;
            mt.sig
                .aliases
                .iter()
                .chain(once(&mt.name))
                .map(move |name| {
                    let part = MethodPart {
                        owner: id.to_string(),
                        name: name.clone(),
                        stat,
                        yard: mt,
                    };
                    (format!("{id}{}{name}", sep(stat)), part)
                })
        })
        .collect()
}

/// A method under construction: its owner and name, its class flag and the entry behind it.
struct MAcc<'a> {
    /// The type the method belongs to.
    owner: String,
    /// The name the method is listed under.
    name: String,
    /// Whether the method is a class method.
    stat: bool,
    /// The method entry the page gives, the last one pushed under the id.
    yard: &'a Entry<RbSig>,
}

/// Folds the steps of one method into its record: the owner, name and class flag come from the
/// first step, and the entry from the last.
fn method_acc<'a>(parts: &[MethodPart<'a>]) -> Option<MAcc<'a>> {
    let first = parts.first()?;
    let last = parts.last()?;
    Some(MAcc {
        owner: first.owner.clone(),
        name: first.name.clone(),
        stat: first.stat,
        yard: last.yard,
    })
}

/// Builds the method or constructor symbol `key` from its entry: signature, visibility, docs and
/// raw fields.
fn method_symbol(key: &str, a: &MAcc<'_>, ctx: &Ctx) -> Symbol {
    let ctor = a.name == "initialize" && !a.stat;
    let kind = if ctor {
        Kind::Constructor
    } else {
        Kind::Method
    };
    let y = a.yard;
    let symbol = Symbol {
        parent: Some(a.owner.clone()),
        modifiers: if a.stat {
            vec!["static".to_string()]
        } else {
            vec![]
        },
        visibility: vis(y.sig.visibility.map(Access::word)),
        signature: Some(signature_of(ctx, &a.owner, y, ctor)),
        ..Symbol::new(key, kind, &a.name)
    };
    let doc = docs_of(y);
    let tags = &y.sig.tags;
    let symbol = with_ext(symbol, |e| method_ext(e, y));
    Symbol {
        docs: clean_doc(&doc),
        internal: is_internal(&doc, tags),
        deprecated: deprecation(y.sig.deprecated, tags),
        annotations: tag_annotations(tags),
        ..symbol
    }
}

/// The extension fields of a method: the YARD method fields, its examples, and its file and line.
fn method_ext(e: Ext, y: &Entry<RbSig>) -> Ext {
    let e = yard_method_ext(e, y).set_examples(&y.sig.tags);
    let e = y.sig.file.iter().fold(e, |e, f| e.set_text("file", f));
    y.sig
        .line
        .into_iter()
        .fold(e, |e, l| e.set_number("line", l))
}

/// An alias the page lists: the type, the alias's name and the method it names.
type Alias = (String, String, String);

/// The aliases of one YARD object, each as the type, the alias and the method it names.
fn alias_list(o: &Entry<RbSig>) -> Vec<Alias> {
    let id = strip_abs(&o.path);
    of_kind(o, "method")
        .filter(|mt| !mt.sig.accessor)
        .flat_map(move |mt| {
            mt.sig
                .aliases
                .iter()
                .map(move |alias| (id.to_string(), alias.clone(), mt.name.clone()))
        })
        .collect()
}

/// Adds one alias. When the method it names is already defined under its own id, the method gets
/// the `alias_of` field; otherwise the alias copies its target's symbol, and is noted as unresolved
/// when the target is missing.
fn add_alias(
    syms: BTreeMap<String, Symbol>,
    notes: Vec<Unresolved>,
    macc: &BTreeMap<String, MAcc<'_>>,
    (owner, new, old): Alias,
) -> (BTreeMap<String, Symbol>, Vec<Unresolved>) {
    let id = format!("{owner}#{new}");
    let old_id = format!("{owner}#{old}");
    let defined = macc.contains_key(&id);
    let existing = syms.get(&id).cloned();
    match (defined, existing) {
        (true, Some(existing)) => {
            let sym = with_ext(existing, |e| e.set_text("alias_of", &old));
            (put_symbol(syms, id, sym), notes)
        }
        _ => {
            let (sym, note) = match syms.get(&old_id) {
                Some(target) => (
                    Symbol {
                        id: id.clone(),
                        name: new.clone(),
                        ..target.clone()
                    },
                    None,
                ),
                None => (
                    Symbol {
                        parent: Some(owner.clone()),
                        visibility: Visibility::Public,
                        ..Symbol::new(id.clone(), Kind::Method, new.clone())
                    },
                    Some(Unresolved {
                        symbol: Some(id.clone()),
                        reason: format!("alias target {old} not found"),
                    }),
                ),
            };
            let sym = with_ext(sym, |e| e.set_text("alias_of", &old));
            (
                put_symbol(syms, id, sym),
                notes.into_iter().chain(note).collect(),
            )
        }
    }
}

/// Whether a symbol of this kind can sit inside a namespace and so takes one as its parent.
fn nested(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Class | Kind::Mixin | Kind::Interface | Kind::Constant | Kind::TypeAlias
    )
}

/// The closest enclosing namespace of an id, searching its prefixes from the innermost outwards.
fn enclosing(id: &str, namespaces: &BTreeSet<String>) -> Option<String> {
    successors(Some(id), |&cur: &&str| {
        cur.rsplit_once("::").map(|(prefix, _)| prefix)
    })
    .skip(1)
    .find(|p| namespaces.contains(*p))
    .map(str::to_string)
}

/// Gives nested symbols their closest enclosing namespace as parent, then marks each symbol
/// internal when it or one of its ancestors is internal.
fn propagate(syms: BTreeMap<String, Symbol>) -> BTreeMap<String, Symbol> {
    let namespaces: BTreeSet<String> = syms
        .values()
        .filter(|s| matches!(s.kind, Kind::Class | Kind::Mixin | Kind::Interface))
        .map(|s| s.id.clone())
        .collect();
    let parents: BTreeMap<String, Option<String>> = syms
        .iter()
        .map(|(k, s)| {
            let parent = s.parent.clone().or_else(|| {
                nested(s.kind)
                    .then(|| enclosing(&s.id, &namespaces))
                    .flatten()
            });
            (k.clone(), parent)
        })
        .collect();
    let internal: BTreeSet<String> = syms
        .values()
        .filter(|s| s.internal)
        .map(|s| s.id.clone())
        .collect();
    syms.into_iter()
        .map(|(k, s)| {
            let parent = parents.get(&k).cloned().flatten();
            let inherited = successors(parent.clone(), |pid| parents.get(pid).cloned().flatten())
                .any(|pid| internal.contains(&pid));
            let symbol = Symbol {
                internal: s.internal || inherited,
                parent,
                ..s
            };
            (k, symbol)
        })
        .collect()
}

/// Lists what HTML lacks for a symbol of its kind, as the `html_lacks` field.
fn html_lacks(s: Symbol) -> Symbol {
    let lacks: &[&str] = match s.kind {
        Kind::Class | Kind::Mixin => &["line", "rbs_declaration"],
        Kind::Constant => &["rbs_type"],
        Kind::Method | Kind::Constructor | Kind::Property => &["rbs_signature", "rbs_overloads"],
        _ => &[],
    };
    if lacks.is_empty() {
        s
    } else {
        with_ext(s, |e| e.set_texts("html_lacks", lacks))
    }
}
