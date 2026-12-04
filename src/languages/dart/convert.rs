//! Builds the snapshot of one package from the typed model the readers produce: the package symbol,
//! then every declaration with its members, the top-level functions, accessors and variables. The
//! snapshot lists them in the order of their ids.

use super::docs::strip_markers;
use super::ext::{self, Pair};
use super::model::{self as dart, Entry, Package, Stub, Supertypes};
use super::types::{Names, mark_scoped};
use crate::model::{
    Deprecation, Kind, Param, ParamKind, SCHEMA_VERSION, Signature, Snapshot, SourceInfo,
    Supertype, Symbol, TypeParam, Unresolved, Visibility,
};
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

/// Builds the snapshot of a package, with the notes the readers made about it.
pub(crate) fn snapshot(pkg: &Package, notes: Vec<Unresolved>) -> Snapshot {
    let names = Names::new(pkg);
    let package = Symbol {
        visibility: Visibility::Public,
        ..Symbol::new(pkg.prefix(), Kind::Package, &pkg.name)
    };
    let package = ext::with(
        package,
        ext::package(&format!("lib/{}", pkg.entry_file), &pkg.referenced),
    );
    let symbols = once(package)
        .chain(sections(pkg, &names))
        .chain(functions(pkg, &names))
        .chain(accessors(pkg, &names))
        .chain(variables(pkg, &names))
        .collect();
    Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "dart".into(),
        package: pkg.name.clone(),
        source: SourceInfo {
            tool: "dartdoc-html (dart doc output)".into(),
            tool_version: None,
            format_version: None,
        },
        symbols: sorted_by(mark_scoped(symbols), |s| s.id.clone()),
        unresolved: sorted_by(notes, |n| (n.symbol.clone(), n.reason.clone())),
    }
}

/// The items in the order of their keys, with equal keys kept in the order they came in.
fn sorted_by<T, K: Ord>(items: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
    items
        .into_iter()
        .enumerate()
        .map(|(i, item)| ((key(&item), i), item))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect()
}

/// The class-like declarations and typedefs of the entry library, and the stubs of its private
/// names, each followed by its members.
fn sections<'a>(pkg: &'a Package, names: &'a Names) -> impl Iterator<Item = Symbol> + 'a {
    let classes = pkg.classes.iter().flat_map(move |e| {
        let interface = e.labels.iter().any(|l| l == "interface");
        let kind = if interface {
            Kind::Interface
        } else {
            Kind::Class
        };
        declaration(names, e, kind, false)
    });
    let mixins = pkg
        .mixins
        .iter()
        .flat_map(move |e| declaration(names, e, Kind::Mixin, false));
    let enums = pkg
        .enums
        .iter()
        .flat_map(move |e| declaration(names, e, Kind::Enum, true));
    let extensions = pkg
        .extensions
        .iter()
        .flat_map(move |e| declaration(names, e, Kind::Extension, false));
    let extension_types = pkg
        .extension_types
        .iter()
        .flat_map(move |e| declaration(names, e, Kind::Other, false));
    let typedefs = pkg.typedefs.iter().map(move |e| typedef(names, e));
    let stubs = pkg.hidden.iter().map(move |s| stub(s));
    classes
        .chain(mixins)
        .chain(enums)
        .chain(extensions)
        .chain(extension_types)
        .chain(typedefs)
        .chain(stubs)
}

/// The top-level functions, each under its exported name.
fn functions(pkg: &Package, names: &Names) -> Vec<Symbol> {
    pkg.functions
        .iter()
        .map(|f| {
            let sym = callable(names, names.top_id(&f.name), Kind::Function, f, None);
            let sym = Symbol {
                modifiers: sym
                    .modifiers
                    .into_iter()
                    .filter(|m| m != "static")
                    .collect(),
                ..sym
            };
            ext::with(
                sym,
                vec![f.sig.declared_in.as_deref().map(ext::declared_in)],
            )
        })
        .collect()
}

/// The top-level getters, then setters. A setter is keyed with a trailing `=`.
fn accessors(pkg: &Package, names: &Names) -> Vec<Symbol> {
    let getters = pkg.getters.iter().map(|g| accessor(names, g, false));
    let setters = pkg.setters.iter().map(|s| accessor(names, s, true));
    getters.chain(setters).collect()
}

/// The top-level variables of the library, as fields of the library.
fn variables(pkg: &Package, names: &Names) -> Vec<Symbol> {
    pkg.variables
        .iter()
        .map(|v| {
            let sym = field(names, names.top_id(&v.name), v, None, true);
            ext::with(
                sym,
                vec![v.sig.declared_in.as_deref().map(ext::declared_in)],
            )
        })
        .collect()
}

/// A top-level getter or setter: a variable of the library, typed by its return or its parameter.
fn accessor(names: &Names, g: &Entry, set: bool) -> Symbol {
    let top = names.top_id(&g.name);
    let id = if set { format!("{top}=") } else { top };
    let sym = callable(names, id, Kind::Property, g, None);
    let ty = if set {
        sym.signature
            .as_ref()
            .and_then(|x| x.params.first())
            .and_then(|p| p.ty.clone())
    } else {
        sym.signature.as_ref().and_then(|x| x.returns.clone())
    };
    let keyword = if set { "set" } else { "get" };
    let sym = Symbol {
        modifiers: sym
            .modifiers
            .into_iter()
            .filter(|m| m != "static")
            .chain(once(keyword.to_string()))
            .collect(),
        ty,
        ..sym
    };
    ext::with(
        sym,
        vec![
            Some(ext::top_level_variable()),
            g.sig.declared_in.as_deref().map(ext::declared_in),
        ],
    )
}

/// A declaration, then its members. An extension type says so in its Dart kind.
fn declaration(names: &Names, e: &Entry, kind: Kind, is_enum: bool) -> Vec<Symbol> {
    let id = names.top_id(&e.name);
    let (members, deduped) = members(names, e, &id, is_enum);
    let sym = base(id, kind, &e.name, Facts::declaration(e), None);
    let sym = Symbol {
        type_params: type_params(names, &e.sig.type_params),
        supertypes: supertypes(names, &e.sig.supers),
        modifiers: modifiers(&e.labels),
        ..sym
    };
    let sym = ext::with(
        sym,
        vec![
            (e.sig.kind == dart::Kind::ExtensionType).then(ext::extension_type),
            e.sig.declared_in.as_deref().map(ext::declared_in),
            deduped,
        ],
    );
    once(sym).chain(members).collect()
}

/// A typedef, with the type it aliases.
fn typedef(names: &Names, e: &Entry) -> Symbol {
    let sym = base(
        names.top_id(&e.name),
        Kind::TypeAlias,
        &e.name,
        Facts::member(e),
        None,
    );
    Symbol {
        ty: e.sig.aliased.as_deref().map(|t| names.type_ref(t, None)),
        ..sym
    }
}

/// A stub of a private name: it is not public API, and only a stub.
fn stub(s: &Stub) -> Symbol {
    let id = format!("{}#{}", s.declared_in, s.name);
    let sym = base(id, Kind::Class, &s.name, Facts::stub(), None);
    let visibility = match sym.visibility {
        Visibility::Public => Visibility::Internal,
        other => other,
    };
    let sym = Symbol { visibility, ..sym };
    ext::with(
        sym,
        vec![
            Some(ext::exported(false)),
            Some(ext::declared_in(&s.declared_in)),
        ],
    )
}

/// The members of a class-like declaration, in the order the snapshot lists them: fields, enum
/// cases, getters, setters, methods and constructors. An accessor whose name a declared field or
/// enum constant stands for is kept aside under `dedupedMembers` of the owner.
fn members(names: &Names, e: &Entry, owner: &str, is_enum: bool) -> (Vec<Symbol>, Option<Pair>) {
    let of =
        |k: dart::Kind| -> Vec<&Entry> { e.members.iter().filter(|m| m.sig.kind == k).collect() };
    let fields = of(dart::Kind::Field);
    let constants = of(dart::Kind::EnumConstant);
    let getters = of(dart::Kind::Getter);
    let setters = of(dart::Kind::Setter);
    let methods = of(dart::Kind::Method);
    let ctors = of(dart::Kind::Constructor);
    let const_names: Vec<&str> = constants.iter().map(|c| c.name.as_str()).collect();
    let dropped: BTreeSet<&str> = const_names
        .iter()
        .copied()
        .chain(fields.iter().map(|f| f.name.as_str()))
        .collect();
    let is_dropped = |name: &str| dropped.contains(name);
    let deduped: Vec<(&str, &Entry)> = getters
        .iter()
        .filter(|g| is_dropped(&g.name))
        .map(|g| ("getters", *g))
        .chain(
            setters
                .iter()
                .filter(|s| is_dropped(&s.name))
                .map(|s| ("setters", *s)),
        )
        .collect();
    let field_syms = fields
        .iter()
        .filter(|f| !const_names.contains(&f.name.as_str()))
        .map(|f| field(names, format!("{owner}.{}", f.name), f, Some(owner), false));
    let enum_syms = if is_enum {
        enum_cases(names, owner, &e.name, &constants, &fields)
    } else {
        vec![]
    };
    let getter_syms = getters
        .iter()
        .filter(|g| !is_dropped(&g.name))
        .map(|g| member_getter(names, owner, g));
    let setter_syms = setters
        .iter()
        .filter(|s| !is_dropped(&s.name))
        .map(|s| member_setter(names, owner, s));
    let method_syms = methods.iter().map(|m| {
        callable(
            names,
            format!("{owner}.{}", m.name),
            Kind::Method,
            m,
            Some(owner),
        )
    });
    let ctor_syms = ctors.iter().map(|c| constructor(names, owner, c));
    let members = field_syms
        .chain(enum_syms)
        .chain(getter_syms)
        .chain(setter_syms)
        .chain(method_syms)
        .chain(ctor_syms)
        .collect();
    (members, ext::deduped(&deduped))
}

/// The symbol of a getter of a class: a property typed by its return type.
fn member_getter(names: &Names, owner: &str, g: &Entry) -> Symbol {
    let sym = callable(
        names,
        format!("{owner}.{}", g.name),
        Kind::Property,
        g,
        Some(owner),
    );
    let ty = sym.signature.as_ref().and_then(|s| s.returns.clone());
    Symbol {
        modifiers: sym
            .modifiers
            .into_iter()
            .chain(once("get".to_string()))
            .collect(),
        ty,
        ..sym
    }
}

/// The symbol of a setter of a class: a property typed by its parameter.
fn member_setter(names: &Names, owner: &str, s: &Entry) -> Symbol {
    let sym = callable(
        names,
        format!("{owner}.{}=", s.name),
        Kind::Property,
        s,
        Some(owner),
    );
    let ty = sym
        .signature
        .as_ref()
        .and_then(|x| x.params.first())
        .and_then(|p| p.ty.clone());
    Symbol {
        modifiers: sym
            .modifiers
            .into_iter()
            .chain(once("set".to_string()))
            .collect(),
        ty,
        ..sym
    }
}

/// The symbol of a constructor, with `factory` when it is one.
fn constructor(names: &Names, owner: &str, c: &Entry) -> Symbol {
    let factory = c.sig.ctor == Some(dart::Ctor::Factory);
    let sym = callable(
        names,
        format!("{owner}.{}", c.name),
        Kind::Constructor,
        c,
        Some(owner),
    );
    let sym = Symbol {
        modifiers: sym
            .modifiers
            .into_iter()
            .chain(factory.then(|| "factory".to_string()))
            .collect(),
        ..sym
    };
    let kind = if factory { "factory" } else { "generative" };
    ext::with(sym, vec![Some(ext::ctor_kind(kind))])
}

/// The enum cases of an enum. Each is typed by the enum and takes the initializer of the field of
/// its name, when the enum declares one.
fn enum_cases(
    names: &Names,
    owner: &str,
    enum_name: &str,
    consts: &[&Entry],
    fields: &[&Entry],
) -> Vec<Symbol> {
    consts
        .iter()
        .map(|&c| {
            let field = fields.iter().find(|f| f.name == c.name).copied();
            let sym = base(
                format!("{owner}.{}", c.name),
                Kind::EnumCase,
                &c.name,
                Facts::member(field.unwrap_or(c)),
                Some(owner),
            );
            Symbol {
                ty: Some(names.type_ref(enum_name, Some(false))),
                value: field.and_then(|f| f.sig.init.clone()),
                ..sym
            }
        })
        .collect()
}

/// The symbol of a field or variable. A `const` one is a constant; a top-level one is a variable.
fn field(names: &Names, id: String, e: &Entry, parent: Option<&str>, top: bool) -> Symbol {
    let f = e.sig.flags;
    let kind = match (top, f.is_const) {
        (true, true) => Kind::Constant,
        (true, false) => Kind::Variable,
        (false, true) if f.is_static => Kind::Constant,
        _ => Kind::Field,
    };
    let sym = base(id, kind, &e.name, Facts::member(e), parent);
    let modifiers = [
        (f.is_static, "static"),
        (f.is_final, "final"),
        (f.is_const, "const"),
        (f.is_late, "late"),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, m)| m.to_string())
    .collect();
    Symbol {
        modifiers,
        ty: e.sig.ty.as_deref().map(|t| names.type_ref(t, None)),
        value: e.sig.init.clone(),
        ..sym
    }
}

/// The symbol of a callable: its signature, its parameters and its static, abstract and const
/// modifiers.
fn callable(names: &Names, id: String, kind: Kind, e: &Entry, parent: Option<&str>) -> Symbol {
    let sym = base(id, kind, &e.name, Facts::member(e), parent);
    let params = e.sig.params.as_deref().unwrap_or(&[]);
    let f = e.sig.flags;
    let modifiers = [
        (f.is_static, "static"),
        (f.is_abstract, "abstract"),
        (f.is_const, "const"),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, m)| m.to_string())
    .collect();
    let sym = Symbol {
        type_params: type_params(names, &e.sig.type_params),
        signature: Some(Signature {
            params: params.iter().map(|p| param(names, p)).collect(),
            returns: e.sig.returns.as_deref().map(|t| names.type_ref(t, None)),
            throws: vec![],
        }),
        modifiers,
        ..sym
    };
    ext::with(sym, vec![ext::parameters(params)])
}

/// A parameter of a signature: its kind says whether it is positional or named, and whether it is
/// required.
fn param(names: &Names, p: &dart::Param) -> Param {
    let (kind, optional) = match p.kind {
        dart::ParamKind::RequiredPositional => (ParamKind::Positional, false),
        dart::ParamKind::OptionalPositional => (ParamKind::Positional, true),
        dart::ParamKind::RequiredNamed => (ParamKind::KeywordOnly, false),
        dart::ParamKind::OptionalNamed => (ParamKind::KeywordOnly, true),
    };
    Param {
        name: p.name.clone(),
        kind,
        ty: p.ty.as_deref().map(|t| names.type_ref(t, None)),
        optional,
        default: p.default.clone(),
    }
}

/// The type parameters of a declaration or callable, with their bounds.
fn type_params(names: &Names, tps: &[dart::TypeParam]) -> Vec<TypeParam> {
    tps.iter()
        .map(|t| TypeParam {
            name: t.name.clone(),
            bounds: t.bound.iter().map(|b| names.type_ref(b, None)).collect(),
            variance: None,
            default: None,
        })
        .collect()
}

/// The supertypes of a declaration, by the relation each plays.
fn supertypes(names: &Names, s: &Supertypes) -> Vec<Supertype> {
    let extends = s.extends.iter().map(|e| Supertype {
        relation: "extends".into(),
        ty: names.type_ref(e, None),
    });
    let others = [
        (&s.implements, "implements"),
        (&s.mixins, "with"),
        (&s.on, "on"),
    ]
    .into_iter()
    .flat_map(move |(list, relation)| {
        list.iter().map(move |t| Supertype {
            relation: relation.into(),
            ty: names.type_ref(t, None),
        })
    });
    extends.chain(others).collect()
}

/// The modifiers a declaration's labels name, in the order the model lists them.
fn modifiers(labels: &[String]) -> Vec<String> {
    [
        ("abstract", "abstract"),
        ("sealed", "sealed"),
        ("base", "base"),
        ("final", "final"),
        ("interface", "interface"),
        ("mixinClass", "mixin"),
    ]
    .into_iter()
    .filter(|(label, _)| labels.iter().any(|l| l == label))
    .map(|(_, m)| m.to_string())
    .collect()
}

/// What a symbol is built from: the annotations its entry carries, its docs, its deprecation, its
/// initializer, and the kind a declaration is dumped as.
struct Facts {
    /// The annotations written on the entry.
    annotations: Vec<String>,
    /// The docstring the page wrote.
    doc: Option<String>,
    /// Whether the entry carries a deprecated badge.
    deprecated: bool,
    /// The initializer the page wrote.
    initializer: Option<String>,
    /// The kind a declaration is dumped as.
    decl_kind: Option<&'static str>,
}

impl Facts {
    /// What a member, a typedef or a library entry says: its labels are its annotations.
    fn member(e: &Entry) -> Self {
        Self {
            annotations: e.labels.clone(),
            doc: e.docs.clone(),
            deprecated: e.sig.deprecated,
            initializer: e.sig.init.clone(),
            decl_kind: None,
        }
    }

    /// What a declaration says. Its labels are modifiers, not annotations, and it is dumped under
    /// its kind.
    fn declaration(e: &Entry) -> Self {
        Self {
            annotations: vec![],
            doc: e.docs.clone(),
            deprecated: e.sig.deprecated,
            initializer: None,
            decl_kind: Some(e.sig.kind.name()),
        }
    }

    /// What a stub declaration says: a class with no docs.
    fn stub() -> Self {
        Self {
            annotations: vec![],
            doc: None,
            deprecated: false,
            initializer: None,
            decl_kind: Some("class"),
        }
    }
}

/// The fields every symbol shares, built from the facts of its entry, with its parent. The
/// visibility follows the name's private `_` parts and the `protected` annotation.
fn base(id: String, kind: Kind, name: &str, facts: Facts, parent: Option<&str>) -> Symbol {
    let Facts {
        annotations,
        doc,
        deprecated,
        initializer,
        decl_kind,
    } = facts;
    let visibility = if name.split('.').any(|p| p.starts_with('_')) {
        Visibility::Private
    } else if annotations.iter().any(|a| ann_name(a) == "protected") {
        Visibility::Protected
    } else {
        Visibility::Public
    };
    let sym = Symbol {
        parent: parent.map(String::from),
        docs: doc.as_deref().and_then(strip_markers),
        deprecated: deprecation(&annotations, deprecated),
        internal: annotations
            .iter()
            .any(|a| matches!(ann_name(a), "internal" | "visibleForTesting")),
        visibility,
        annotations,
        ..Symbol::new(id, kind, name)
    };
    ext::with(
        sym,
        vec![
            doc.as_deref().map(ext::doc),
            initializer.as_deref().map(ext::initializer),
            decl_kind.map(ext::kind),
        ],
    )
}

/// The deprecation of a symbol: from its `deprecated` badge, or from a `Deprecated` annotation and
/// its message.
fn deprecation(annotations: &[String], deprecated: bool) -> Option<Deprecation> {
    let ann = annotations
        .iter()
        .find(|a| ann_name(a) == "Deprecated" || a.as_str() == "deprecated");
    if !deprecated && ann.is_none() {
        return None;
    }
    let message = ann.and_then(|a| a.find('(').and_then(|i| string_literal(&a[i + 1..])));
    Some(Deprecation {
        message,
        since: None,
        for_removal: false,
    })
}

/// The name of an annotation: without its arguments and its library prefix.
fn ann_name(a: &str) -> &str {
    let n = a.split('(').next().unwrap_or(a).trim();
    n.rsplit('.').next().unwrap_or(n)
}

/// The text of the string literal an annotation argument starts with.
fn string_literal(src: &str) -> Option<String> {
    let src = src.trim().trim_start_matches("message:").trim();
    let src = src.strip_prefix('r').unwrap_or(src);
    let q = src.chars().next().filter(|c| ['\'', '"'].contains(c))?;
    let rest = &src[1..];
    let end = rest.find(q)?;
    Some(rest[..end].to_string())
}
