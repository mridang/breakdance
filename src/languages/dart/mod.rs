//! Dart adapter. The input is the HTML `dart doc` writes ([`adapt_html`], the main path): the
//! library page and one page per class, enum, mixin, extension or extension type, plus the
//! member pages for annotations. The JSON dump of the analyzer-based extractor
//! (`languages/dart/code/extractor/bin/extract.dart`, kept for reference) is read by [`adapt`], and
//! the unit tests use it to check the HTML path against the same API. Both produce a [`Snapshot`].
//! The dartdoc `index.json` is not supported (it has no signatures).
//!
//! Decisions (both inputs):
//! - Ids are `package:<pkg>/<entry-without-lib/>#Name` for top-level declarations (the entry
//!   library, which is what consumers import, so moving a class between `src/` files is not a
//!   change), `Owner.member` for members, `Owner.name=` for setters and `Owner.new` /
//!   `Owner.named` for constructors. The defining library is kept in `ext["declaredIn"]`.
//! - A `Package` symbol carries the `export` directives (`show`/`hide`) in `ext["exports"]`.
//!   The emitter has already applied them to the namespace.
//! - Kinds: class/mixin/enum/extension/typedef map directly, and an `interface` class is
//!   `Kind::Interface`; extension types are
//!   `Kind::Other` with `ext["dartKind"] = "extension_type"`; getters and setters are
//!   `Property` (modifier `get`/`set`); `static const` fields are `Constant`; enum constants
//!   are `EnumCase`. Top-level getters (how the emitter reports top-level variables) are
//!   `Property` with `ext["topLevelVariable"] = true`.
//! - De-duplication: the emitter lists a field and its implicit getter/setter separately. A
//!   declared field wins and its accessors are dropped; a synthetic field (backing explicit
//!   accessors, `values`, extension-type representation) is dropped in favour of the
//!   accessors. Enum constants drop their static field and getter.
//! - Visibility: leading underscore is `Private`; `@protected` is `Protected`;
//!   `@visibleForTesting` and `@internal` keep `Public` but set `internal: true`.
//! - Parameters: positional (required or optional) are `Positional`, named are `KeywordOnly`;
//!   `optional` is false for required positional/named. `covariant`, `initializingFormal` and
//!   `superFormal` flags go to `ext["paramFlags"]`.
//! - Supertypes use relations `extends`, `implements`, `with`, `on` (mixin `on` and the
//!   extension's extended type).
//! - Hidden declarations: package types that the public API names but the entry does not export
//!   (`hidden` in the dump, e.g. a `_Private` class or one in a `src/` file the entry leaves out)
//!   are symbols with `Visibility::Internal` (`Private` when underscored) and `ext["exported"] =
//!   false`, id `<declaredIn>#Name`.
//! - Type origin: names declared in the dump are `Internal` (with `target` = their id). Otherwise
//!   the dump's `referencedTypes` gives the declaring library of every type the public API names:
//!   `dart:` is `Builtin`, this package's libraries are `Internal`, another package is `External`
//!   (with `target` = `<its library>#Name`, the id its own extraction would give). A name declared
//!   by several libraries is not classified. Without `referencedTypes` (older dumps) a curated
//!   list of dart:core/async/typed_data/convert/io names is `Builtin`. A generic type parameter in
//!   scope is `TypeParam` with no target, and everything else is `Unknown`. Function and record
//!   types are kept as text only, so type parameters inside them are not marked.
//! - Deprecation comes from `deprecated` and the `Deprecated(...)` annotation text.
//!
//! HTML input ([`adapt_html`]): the pages `dart doc` writes. They are turned into the dump the
//! JSON path reads, so the rules above apply unchanged.
//! - Pages: the library page (`<lib>/index.html`: package name, entry file from the breadcrumb,
//!   top-level functions, properties, constants and typedefs), the class pages (`<Name>-class`,
//!   `-enum`, `-mixin`, `-extension`, `-extension-type`, or a bare `<Name>.html` for an enum,
//!   extension or typedef, the kind is read from the heading) and the member pages
//!   (`<Owner>/<member>.html`). The sidebars and search pages are ignored.
//! - Declarations: the `<dt>` rows of each `section.summary` (`span.name`, `span.signature` with
//!   `span.parameter` / `span.type-annotation` / `span.returntype`, the `deprecated` name and the
//!   `.features` badges), and `section.desc` for the docs. Inherited members and members an
//!   extension provides (`p.from-extension`) are not the declaration's own, so they are skipped.
//!   Enum constants are the `values` section. A property with a read-only arrow is a getter unless
//!   it has the `final` badge; a read-write one is a field. Named and optional parameters are read
//!   from the braces and brackets between the parameter spans.
//! - Annotations and `factory`: dartdoc's summary rows do not show `@visibleForTesting`,
//!   `@internal` or `@Deprecated(...)`, and a class page carries no source. A member's own page
//!   does: its `Implementation` block starts with the annotations and the `factory` keyword. Those
//!   are read from the member pages in the input and attached to the member of the same owner.
//! - Origin comes from the `href` of each type link: `api.dart.dev/.../dart-core/...` is
//!   `dart:core`, `pub.dev/documentation/<pkg>/...` or `../<dir>/...` of another library is a
//!   dependency, and the package's own library directories are its own types.
//! - Properties: the summary row gives `→` (read-only, with `no setter` or `final`), `←` (write-only,
//!   `no getter`) or `↔` (`getter/setter pair`). A `↔` row is a getter with its setter when the
//!   member page declares `get name`, and a plain field otherwise; the member page is the only
//!   place that tells them apart. A `→` row whose page declares no getter (a `const`) is a field.
//!   A getter-and-setter pair yields a setter of the getter's type named `value`, since the HTML
//!   does not show the setter's own parameter.
//! - Limits, which the HTML does not carry (the ext fields and notes say which): the annotations
//!   of a class itself (`@immutable`, `@visibleForTesting` on a class) are not on the class page
//!   (checked on every class, enum and mixin page of the sample packages: none), so a class has
//!   none; the bounds of an extension's `on` clause are not read; implicit constructors are not
//!   listed on the pages.
//! - Limits of dartdoc: it documents only the exported public namespace and does not link types of
//!   path dependencies, so an unlinked type is either unexported or a dependency and its origin
//!   stays `Unknown` (listed in `unresolved`); an unlinked `_Name` is library-private and
//!   becomes a stub class with `Visibility::Private` and `exported: false`, so a leak through it
//!   stays visible, but its members are unknown. A name re-exported from another library (a
//!   `src/` file) is documented on that library's pages, so it is not in the entry's snapshot;
//!   one library per snapshot (the others are skipped and noted). A package whose `lib/` holds
//!   two libraries with one name makes `dart doc` fail, so it has no HTML to read.

pub mod diff;

use crate::model::*;
use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

type Obj = Map<String, Value>;

const BUILTINS: &[&str] = &[
    "int",
    "double",
    "num",
    "String",
    "bool",
    "void",
    "dynamic",
    "Object",
    "Null",
    "Never",
    "List",
    "Map",
    "Set",
    "Future",
    "Stream",
    "Iterable",
    "Iterator",
    "Function",
    "Type",
    "Enum",
    "Record",
    "Duration",
    "DateTime",
    "Uri",
    "Comparable",
    "Exception",
    "Error",
    "Symbol",
    "BigInt",
    "RegExp",
    "StackTrace",
    "Sink",
    "Stopwatch",
    "FutureOr",
    "StringBuffer",
    "Pattern",
    "Match",
    "Uint8List",
    "ByteData",
    "ByteBuffer",
    "Int32List",
    "Uint16List",
    "Float64List",
    "StreamController",
    "StreamSubscription",
    "Completer",
    "Timer",
    "Zone",
    "Stdout",
    "File",
    "Directory",
    "FileSystemEntity",
    "Process",
    "Socket",
    "HttpClient",
    "Platform",
    "Link",
    "FormatException",
    "ArgumentError",
    "StateError",
    "UnsupportedError",
    "Codec",
    "Encoding",
    "Converter",
    "Utf8Codec",
    "JsonCodec",
    "AsyncError",
    "RangeError",
    "UnimplementedError",
    "IOException",
    "FileMode",
    "ProcessResult",
    "Stdin",
    "InternetAddress",
    "Deprecated",
];

struct Ctx {
    names: BTreeMap<String, String>,
    prefix: String,
    package: String,
    /// Every type the public API names, with the libraries that declare a type of that name.
    libs: BTreeMap<String, Vec<String>>,
}

impl Ctx {
    fn top_id(&self, name: &str) -> String {
        format!("{}#{}", self.prefix, name)
    }
}

/// Origin of a type from the libraries that declare it: `dart:` is a builtin, the package's own
/// libraries are internal, any other package is a dependency. A name declared by more than one
/// library is not classified.
fn origin_of(libs: &[String], package: &str) -> Option<Origin> {
    let [lib] = libs else { return None };
    if lib.starts_with("dart:") {
        Some(Origin::Builtin)
    } else if lib.starts_with(&format!("package:{package}/")) {
        Some(Origin::Internal)
    } else if lib.starts_with("package:") {
        Some(Origin::External)
    } else {
        None
    }
}

/// Id of a top-level declaration. Exported ones are keyed by the entry library, as consumers
/// import them. Hidden ones are keyed by the library that declares them, since the entry does not
/// name them.
fn top_level_id(sec: &str, d: &Obj, name: &str, ctx: &Ctx) -> String {
    if sec == "hidden" {
        format!(
            "{}#{}",
            s(d, "declaredIn").unwrap_or(ctx.prefix.as_str()),
            name
        )
    } else {
        ctx.top_id(name)
    }
}

fn s<'a>(o: &'a Obj, k: &str) -> Option<&'a str> {
    o.get(k).and_then(Value::as_str)
}
fn b(o: &Obj, k: &str) -> bool {
    o.get(k).and_then(Value::as_bool).unwrap_or(false)
}
fn arr<'a>(o: &'a Obj, k: &str) -> Vec<&'a Value> {
    o.get(k)
        .and_then(Value::as_array)
        .map(|a| a.iter().collect())
        .unwrap_or_default()
}
fn objs<'a>(o: &'a Obj, k: &str) -> Vec<&'a Obj> {
    arr(o, k).into_iter().filter_map(Value::as_object).collect()
}
fn strs(o: &Obj, k: &str) -> Vec<String> {
    arr(o, k)
        .into_iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect()
}

fn norm(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn split_top(inner: &str) -> Vec<String> {
    let (mut out, mut depth, mut cur) = (vec![], 0i32, String::new());
    for c in inner.chars() {
        match c {
            '<' | '(' | '{' | '[' => depth += 1,
            '>' | ')' | '}' | ']' => depth -= 1,
            _ => {}
        }
        if c == ',' && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn type_ref(text: &str, nullable: Option<bool>, ctx: &Ctx) -> TypeRef {
    let text = norm(text);
    let (base, q) = match text.strip_suffix('?') {
        Some(x) => (x.trim_end().to_string(), true),
        None => (text.clone(), false),
    };
    let nullable = nullable.or(match base.as_str() {
        "dynamic" | "Null" => Some(true),
        "void" | "Never" => None,
        _ => Some(q),
    });
    let mut t = TypeRef {
        text,
        origin: Origin::Unknown,
        target: None,
        args: vec![],
        nullable,
    };
    if base.starts_with('(') || base.contains(" Function") || base.starts_with("Function(") {
        return t;
    }
    let (name, args) = match (base.find('<'), base.ends_with('>')) {
        (Some(i), true) => (&base[..i], split_top(&base[i + 1..base.len() - 1])),
        _ => (base.as_str(), vec![]),
    };
    t.args = args.iter().map(|a| type_ref(a, None, ctx)).collect();
    if let Some(id) = ctx.names.get(name) {
        t.origin = Origin::Internal;
        t.target = Some(id.clone());
    } else if let Some(libs) = ctx.libs.get(name)
        && let Some(origin) = origin_of(libs, &ctx.package)
    {
        t.origin = origin;
        if origin == Origin::External {
            // The dependency's own id, as its extraction would name it.
            t.target = Some(format!("{}#{}", libs[0], name));
        }
    } else if BUILTINS.contains(&name) {
        t.origin = Origin::Builtin;
    }
    t
}

fn strip_docs(d: &str) -> Option<String> {
    let lines: Vec<String> = d
        .lines()
        .map(|l| {
            let l = l.trim_start();
            if let Some(r) = l.strip_prefix("///") {
                r.strip_prefix(' ').unwrap_or(r).to_string()
            } else {
                l.trim_start_matches("/**")
                    .trim_end_matches("*/")
                    .trim_start_matches('*')
                    .trim()
                    .to_string()
            }
        })
        .collect();
    let t = lines.join("\n").trim().to_string();
    if t.is_empty() { None } else { Some(t) }
}

fn ann_name(a: &str) -> &str {
    let n = a.split('(').next().unwrap_or(a).trim();
    n.rsplit('.').next().unwrap_or(n)
}

fn string_literal(src: &str) -> Option<String> {
    let src = src.trim().trim_start_matches("message:").trim();
    let src = src.strip_prefix('r').unwrap_or(src);
    let q = src.chars().next().filter(|c| *c == '\'' || *c == '"')?;
    let rest = &src[1..];
    let end = rest.find(q)?;
    Some(rest[..end].to_string())
}

fn deprecation(o: &Obj, anns: &[String]) -> Option<Deprecation> {
    let ann = anns
        .iter()
        .find(|a| ann_name(a) == "Deprecated" || *a == "deprecated");
    if !b(o, "deprecated") && ann.is_none() {
        return None;
    }
    let message = ann.and_then(|a| a.find('(').and_then(|i| string_literal(&a[i + 1..])));
    Some(Deprecation {
        message,
        since: None,
        for_removal: false,
    })
}

/// Fill the fields every declaration shares.
fn base(id: String, kind: Kind, name: &str, o: &Obj, parent: Option<&str>, ctx: &Ctx) -> Symbol {
    let _ = ctx;
    let mut sym = Symbol::new(id, kind, name);
    sym.parent = parent.map(String::from);
    sym.annotations = strs(o, "annotations");
    sym.docs = s(o, "doc").and_then(strip_docs);
    sym.deprecated = deprecation(o, &sym.annotations);
    // Input fields with no shared slot (or converted to an enum / stripped form) keep their
    // original value under their own name.
    for key in [
        "doc",
        "kind",
        "nullable",
        "synthetic",
        "initializer",
        "default",
    ] {
        if let Some(v) = o.get(key) {
            sym.ext.insert(key.to_string(), v.clone());
        }
    }
    let names: Vec<&str> = sym.annotations.iter().map(|a| ann_name(a)).collect();
    sym.internal = names
        .iter()
        .any(|n| matches!(*n, "internal" | "visibleForTesting"));
    sym.visibility = if name.split('.').any(|p| p.starts_with('_')) {
        Visibility::Private
    } else if names.contains(&"protected") {
        Visibility::Protected
    } else {
        Visibility::Public
    };
    sym
}

fn type_params(o: &Obj, ctx: &Ctx) -> Vec<TypeParam> {
    objs(o, "typeParameters")
        .into_iter()
        .map(|p| TypeParam {
            name: s(p, "name").unwrap_or("").to_string(),
            bounds: s(p, "bound")
                .map(|x| vec![type_ref(x, None, ctx)])
                .unwrap_or_default(),
            variance: None,
            default: None,
        })
        .collect()
}

fn signature(o: &Obj, ctx: &Ctx, unresolved: &mut Vec<Unresolved>, id: &str) -> (Signature, Value) {
    let mut flags = Map::new();
    let mut params = vec![];
    for p in objs(o, "parameters") {
        let name = s(p, "name").unwrap_or("").to_string();
        let (kind, optional) = match s(p, "kind").unwrap_or("") {
            "requiredPositional" => (ParamKind::Positional, false),
            "optionalPositional" => (ParamKind::Positional, true),
            "requiredNamed" => (ParamKind::KeywordOnly, false),
            "optionalNamed" => (ParamKind::KeywordOnly, true),
            other => {
                unresolved.push(Unresolved {
                    symbol: Some(id.to_string()),
                    reason: format!("parameter {name}: unknown kind {other:?}"),
                });
                (ParamKind::Positional, false)
            }
        };
        let f: Vec<&str> = ["covariant", "initializingFormal", "superFormal"]
            .into_iter()
            .filter(|k| b(p, k))
            .collect();
        if !f.is_empty() {
            flags.insert(name.clone(), json!(f));
        }
        params.push(Param {
            name,
            kind,
            ty: s(p, "type").map(|t| type_ref(t, p.get("nullable").and_then(Value::as_bool), ctx)),
            optional,
            default: s(p, "default").map(String::from),
        });
    }
    let sig = Signature {
        params,
        returns: s(o, "returnType").map(|t| type_ref(t, None, ctx)),
        throws: vec![],
    };
    (sig, Value::Object(flags))
}

fn callable(
    id: String,
    kind: Kind,
    name: &str,
    o: &Obj,
    parent: Option<&str>,
    ctx: &Ctx,
    unresolved: &mut Vec<Unresolved>,
) -> Symbol {
    let mut sym = base(id.clone(), kind, name, o, parent, ctx);
    sym.type_params = type_params(o, ctx);
    let (sig, flags) = signature(o, ctx, unresolved, &id);
    sym.signature = Some(sig);
    let raw_params: Vec<Value> = objs(o, "parameters")
        .into_iter()
        .map(|p| {
            let mut m = Map::new();
            for key in ["name", "kind", "nullable"] {
                if let Some(v) = p.get(key) {
                    m.insert(key.to_string(), v.clone());
                }
            }
            Value::Object(m)
        })
        .collect();
    if !raw_params.is_empty() {
        sym.ext
            .insert("parameters".into(), Value::Array(raw_params));
    }
    if flags.as_object().is_some_and(|m| !m.is_empty()) {
        sym.ext.insert("paramFlags".into(), flags);
    }
    for (key, m) in [
        ("static", "static"),
        ("abstract", "abstract"),
        ("external", "external"),
        ("async", "async"),
        ("generator", "generator"),
        ("const", "const"),
    ] {
        if b(o, key) {
            sym.modifiers.push(m.to_string());
        }
    }
    sym
}

fn field_sym(
    id: String,
    name: &str,
    o: &Obj,
    parent: Option<&str>,
    ctx: &Ctx,
    top: bool,
) -> Symbol {
    let konst = b(o, "const");
    let kind = match (top, konst) {
        (true, true) => Kind::Constant,
        (true, false) => Kind::Variable,
        (false, true) if b(o, "static") => Kind::Constant,
        _ => Kind::Field,
    };
    let mut sym = base(id, kind, name, o, parent, ctx);
    for (key, m) in [
        ("static", "static"),
        ("final", "final"),
        ("const", "const"),
        ("late", "late"),
    ] {
        if b(o, key) {
            sym.modifiers.push(m.to_string());
        }
    }
    sym.ty = s(o, "type").map(|t| type_ref(t, o.get("nullable").and_then(Value::as_bool), ctx));
    sym.value = s(o, "initializer").map(String::from);
    sym
}

fn members(
    o: &Obj,
    owner: &str,
    is_enum: bool,
    ctx: &Ctx,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
) {
    let fields = objs(o, "fields");
    let getters = objs(o, "getters");
    let setters = objs(o, "setters");
    // An enum constant is a name (analyzer JSON) or an object with its docs (HTML).
    let const_objs: Vec<Obj> = arr(o, "constants")
        .into_iter()
        .filter_map(|v| match v {
            Value::String(n) => {
                let mut m = Obj::new();
                m.insert("name".into(), json!(n));
                Some(m)
            }
            Value::Object(m) => Some(m.clone()),
            _ => None,
        })
        .collect();
    let constants: Vec<String> = const_objs
        .iter()
        .filter_map(|c| s(c, "name").map(String::from))
        .collect();
    let getter_names: BTreeSet<&str> = getters.iter().filter_map(|g| s(g, "name")).collect();
    let setter_names: BTreeSet<&str> = setters.iter().filter_map(|g| s(g, "name")).collect();
    // Names whose accessors are redundant because a declared field represents them.
    let mut drop_accessor: BTreeSet<&str> = constants.iter().map(String::as_str).collect();
    let owner_idx = out.len().saturating_sub(1);
    let mut deduped: Vec<Value> = vec![];
    for f in &fields {
        let Some(n) = s(f, "name") else { continue };
        let synthetic = b(f, "synthetic");
        let has_acc = getter_names.contains(n) || setter_names.contains(n);
        if constants.iter().any(|c| c == n) {
            continue;
        }
        if synthetic && has_acc {
            deduped.push(json!({"section": "fields", "member": f}));
            continue;
        }
        drop_accessor.insert(n);
        out.push(field_sym(
            format!("{owner}.{n}"),
            n,
            f,
            Some(owner),
            ctx,
            false,
        ));
    }
    if is_enum {
        for co in &const_objs {
            let Some(c) = s(co, "name") else { continue };
            let init = fields.iter().find(|f| s(f, "name") == Some(c));
            let mut sym = base(
                format!("{owner}.{c}"),
                Kind::EnumCase,
                c,
                init.copied().unwrap_or(co),
                Some(owner),
                ctx,
            );
            sym.ty = Some(type_ref(
                owner.rsplit('#').next().unwrap_or(owner),
                Some(false),
                ctx,
            ));
            sym.value = init.and_then(|f| s(f, "initializer")).map(String::from);
            out.push(sym);
        }
    }
    for g in getters {
        let Some(n) = s(g, "name") else { continue };
        if drop_accessor.contains(n) {
            deduped.push(json!({"section": "getters", "member": g}));
            continue;
        }
        let mut sym = callable(
            format!("{owner}.{n}"),
            Kind::Property,
            n,
            g,
            Some(owner),
            ctx,
            unresolved,
        );
        sym.modifiers.push("get".into());
        sym.ty = sym.signature.as_ref().and_then(|x| x.returns.clone());
        out.push(sym);
    }
    for g in setters {
        let Some(n) = s(g, "name") else { continue };
        if drop_accessor.contains(n) {
            deduped.push(json!({"section": "setters", "member": g}));
            continue;
        }
        let mut sym = callable(
            format!("{owner}.{n}="),
            Kind::Property,
            n,
            g,
            Some(owner),
            ctx,
            unresolved,
        );
        sym.modifiers.push("set".into());
        sym.ty = sym
            .signature
            .as_ref()
            .and_then(|x| x.params.first())
            .and_then(|p| p.ty.clone());
        out.push(sym);
    }
    for m in objs(o, "methods") {
        let Some(n) = s(m, "name") else {
            unresolved.push(Unresolved {
                symbol: Some(owner.into()),
                reason: "method without name".into(),
            });
            continue;
        };
        out.push(callable(
            format!("{owner}.{n}"),
            Kind::Method,
            n,
            m,
            Some(owner),
            ctx,
            unresolved,
        ));
    }
    for c in objs(o, "constructors") {
        let n = s(c, "name").unwrap_or("new");
        let mut sym = callable(
            format!("{owner}.{n}"),
            Kind::Constructor,
            n,
            c,
            Some(owner),
            ctx,
            unresolved,
        );
        let ck = s(c, "ctorKind").unwrap_or("generative");
        if ck == "factory" {
            sym.modifiers.push("factory".into());
        }
        sym.ext.insert("ctorKind".into(), json!(ck));
        if let Some(r) = s(c, "redirectsTo") {
            sym.ext.insert("redirectsTo".into(), json!(r));
        }
        if b(c, "default") {
            sym.ext.insert("implicit".into(), json!(true));
        }
        out.push(sym);
    }
    if !deduped.is_empty() && owner_idx < out.len() && out[owner_idx].id == owner {
        out[owner_idx]
            .ext
            .insert("dedupedMembers".into(), Value::Array(deduped));
    }
}

fn supertypes(o: &Obj, ctx: &Ctx) -> Vec<Supertype> {
    let mut v = vec![];
    if let Some(e) = s(o, "extends") {
        v.push(Supertype {
            relation: "extends".into(),
            ty: type_ref(e, None, ctx),
        });
    }
    for (key, rel) in [
        ("implements", "implements"),
        ("mixins", "with"),
        ("on", "on"),
    ] {
        for t in strs(o, key) {
            v.push(Supertype {
                relation: rel.into(),
                ty: type_ref(&t, None, ctx),
            });
        }
    }
    v
}

/// Marks each reference to a type parameter in scope (the `T` of `Future<T>`) as
/// [`Origin::TypeParam`] with no target, recursing into the arguments.
fn mark_type_params(t: &mut TypeRef, scope: &[String]) {
    let base = t.text.trim_end_matches('?').trim_end();
    if t.args.is_empty() && scope.iter().any(|p| p == base) {
        t.origin = Origin::TypeParam;
        t.target = None;
    }
    for a in &mut t.args {
        mark_type_params(a, scope);
    }
}

/// Every type reference a symbol owns, mutably.
fn type_refs_mut(sym: &mut Symbol) -> Vec<&mut TypeRef> {
    let mut v: Vec<&mut TypeRef> = Vec::new();
    v.extend(sym.ty.as_mut());
    if let Some(sig) = sym.signature.as_mut() {
        for p in &mut sig.params {
            v.extend(p.ty.as_mut());
        }
        v.extend(sig.returns.as_mut());
        v.extend(sig.throws.iter_mut());
    }
    for s in &mut sym.supertypes {
        v.push(&mut s.ty);
    }
    for tp in &mut sym.type_params {
        v.extend(tp.bounds.iter_mut());
        v.extend(tp.default.as_mut());
    }
    v
}

/// A type parameter is in scope in its owner and in every member of that owner, so a method
/// sees both its own parameters and its class's. Runs after all symbols exist so that the
/// owner's parameters are known.
fn mark_scoped_type_params(syms: &mut [Symbol]) {
    let declared: BTreeMap<String, Vec<String>> = syms
        .iter()
        .map(|s| {
            (
                s.id.clone(),
                s.type_params.iter().map(|p| p.name.clone()).collect(),
            )
        })
        .collect();
    for sym in syms.iter_mut() {
        let mut scope: Vec<String> = sym.type_params.iter().map(|p| p.name.clone()).collect();
        if let Some(outer) = sym.parent.as_ref().and_then(|p| declared.get(p)) {
            scope.extend(outer.iter().cloned());
        }
        if scope.is_empty() {
            continue;
        }
        for t in type_refs_mut(sym) {
            mark_type_params(t, &scope);
        }
    }
}

/// Convert the raw dart tool output into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let v: Value = serde_json::from_str(input).map_err(|e| anyhow!("invalid dart JSON: {e}"))?;
    adapt_value(&v, "extractors/dart-analyzer/bin/extract.dart", Vec::new())
}

/// Convert `dart doc` HTML pages (the library page and one page per class, enum, mixin or
/// extension) into a [`Snapshot`].
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let (dump, notes) = html::dump(pages)?;
    adapt_value(&dump, "dartdoc-html (dart doc output)", notes)
}

fn adapt_value(v: &Value, tool: &str, extra: Vec<Unresolved>) -> Result<Snapshot> {
    let Some(root) = v.as_object() else {
        bail!("dart JSON must be an object")
    };
    let Some(package) = s(root, "package") else {
        bail!("dart JSON has no `package`")
    };
    let entry = s(root, "entry").unwrap_or("");
    let lib = entry.strip_prefix("lib/").unwrap_or(entry);
    let prefix = format!("package:{package}/{lib}");

    let libs: BTreeMap<String, Vec<String>> = root
        .get("referencedTypes")
        .and_then(Value::as_object)
        .map(|m| {
            m.iter()
                .map(|(name, libs)| {
                    let libs = libs
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str().map(String::from))
                                .collect()
                        })
                        .unwrap_or_default();
                    (name.clone(), libs)
                })
                .collect()
        })
        .unwrap_or_default();
    let mut ctx = Ctx {
        names: BTreeMap::new(),
        prefix: prefix.clone(),
        package: package.to_string(),
        libs,
    };
    // `hidden` last, so an exported declaration keeps a name that both lists share.
    let sections = [
        "classes",
        "mixins",
        "enums",
        "extensions",
        "extensionTypes",
        "typedefs",
        "hidden",
    ];
    for sec in sections {
        for d in objs(root, sec) {
            if let Some(n) = s(d, "exportedAs").or(s(d, "name")) {
                let id = top_level_id(sec, d, n, &ctx);
                ctx.names.entry(n.to_string()).or_insert(id);
            }
        }
    }

    let mut out: Vec<Symbol> = vec![];
    let mut unresolved = extra;

    let mut pkg = Symbol::new(prefix.clone(), Kind::Package, package);
    pkg.visibility = Visibility::Public;
    pkg.ext.insert("entry".into(), json!(entry));
    pkg.ext.insert(
        "exports".into(),
        root.get("exports").cloned().unwrap_or(json!([])),
    );
    if let Some(rt) = root.get("referencedTypes") {
        pkg.ext.insert("referencedTypes".into(), rt.clone());
    }
    out.push(pkg);

    for sec in sections {
        for d in objs(root, sec) {
            let Some(name) = s(d, "exportedAs").or(s(d, "name")) else {
                unresolved.push(Unresolved {
                    symbol: None,
                    reason: format!("{sec} entry without name"),
                });
                continue;
            };
            let id = top_level_id(sec, d, name, &ctx);
            let kind = match sec {
                // `interface class` is an interface, which the exposed-interface check looks for.
                "classes" | "hidden" if b(d, "interface") => Kind::Interface,
                "classes" => Kind::Class,
                "mixins" => Kind::Mixin,
                "enums" => Kind::Enum,
                "extensions" => Kind::Extension,
                "typedefs" => Kind::TypeAlias,
                "hidden" => match s(d, "kind") {
                    Some("mixin") => Kind::Mixin,
                    Some("enum") => Kind::Enum,
                    Some("class") => Kind::Class,
                    _ => Kind::Other,
                },
                _ => Kind::Other,
            };
            let mut sym = base(id.clone(), kind, name, d, None, &ctx);
            if sec == "hidden" {
                // Declared in a package library but not exported by the entry: not public API.
                if sym.visibility == Visibility::Public {
                    sym.visibility = Visibility::Internal;
                }
                sym.ext.insert("exported".into(), json!(false));
            }
            sym.type_params = type_params(d, &ctx);
            sym.supertypes = supertypes(d, &ctx);
            if let Some(e) = s(d, "extendedType") {
                sym.supertypes.push(Supertype {
                    relation: "on".into(),
                    ty: type_ref(e, None, &ctx),
                });
            }
            for (key, m) in [
                ("abstract", "abstract"),
                ("sealed", "sealed"),
                ("base", "base"),
                ("final", "final"),
                ("interface", "interface"),
                ("mixinClass", "mixin"),
            ] {
                if b(d, key) {
                    sym.modifiers.push(m.to_string());
                }
            }
            if sec == "typedefs" {
                sym.ty = s(d, "aliasedType").map(|t| type_ref(t, None, &ctx));
            }
            if sec == "extensionTypes" {
                sym.ext.insert("dartKind".into(), json!("extension_type"));
                if let Some(r) = s(d, "representation") {
                    sym.ext.insert("representation".into(), json!(r));
                }
            }
            if let Some(dl) = s(d, "declaredIn") {
                sym.ext.insert("declaredIn".into(), json!(dl));
            }
            out.push(sym);
            let is_enum = sec == "enums" || (sec == "hidden" && s(d, "kind") == Some("enum"));
            members(d, &id, is_enum, &ctx, &mut out, &mut unresolved);
        }
    }

    for f in objs(root, "functions") {
        let Some(name) = s(f, "exportedAs").or(s(f, "name")) else {
            continue;
        };
        let mut sym = callable(
            ctx.top_id(name),
            Kind::Function,
            name,
            f,
            None,
            &ctx,
            &mut unresolved,
        );
        sym.modifiers.retain(|m| m != "static");
        if let Some(dl) = s(f, "declaredIn") {
            sym.ext.insert("declaredIn".into(), json!(dl));
        }
        out.push(sym);
    }
    for (key, set) in [("getters", false), ("setters", true)] {
        for g in objs(root, key) {
            let Some(name) = s(g, "exportedAs").or(s(g, "name")) else {
                continue;
            };
            let id = if set {
                format!("{}=", ctx.top_id(name))
            } else {
                ctx.top_id(name)
            };
            let mut sym = callable(id, Kind::Property, name, g, None, &ctx, &mut unresolved);
            sym.modifiers.retain(|m| m != "static");
            sym.modifiers.push(if set { "set" } else { "get" }.into());
            sym.ty = if set {
                sym.signature
                    .as_ref()
                    .and_then(|x| x.params.first())
                    .and_then(|p| p.ty.clone())
            } else {
                sym.signature.as_ref().and_then(|x| x.returns.clone())
            };
            sym.ext.insert("topLevelVariable".into(), json!(true));
            if let Some(dl) = s(g, "declaredIn") {
                sym.ext.insert("declaredIn".into(), json!(dl));
            }
            out.push(sym);
        }
    }
    for f in objs(root, "variables") {
        let Some(name) = s(f, "exportedAs").or(s(f, "name")) else {
            continue;
        };
        let mut sym = field_sym(ctx.top_id(name), name, f, None, &ctx, true);
        if let Some(dl) = s(f, "declaredIn") {
            sym.ext.insert("declaredIn".into(), json!(dl));
        }
        out.push(sym);
    }

    mark_scoped_type_params(&mut out);
    out.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "dart".into(),
        package: package.into(),
        source: SourceInfo {
            tool: tool.into(),
            tool_version: None,
            format_version: None,
        },
        symbols: out,
        unresolved,
    })
}

/// Reads the `dart doc` page layout into the dump format the JSON adapter reads.
mod html {
    use super::*;
    use scraper::{ElementRef, Html, Selector, node::Node};

    fn sel(s: &str) -> Selector {
        Selector::parse(s).expect("static selector")
    }

    fn has_class(e: &ElementRef, c: &str) -> bool {
        e.value()
            .attr("class")
            .is_some_and(|v| v.split_whitespace().any(|x| x == c))
    }

    fn text(e: ElementRef) -> String {
        norm(&e.text().collect::<String>())
    }

    /// Names the pages do not link: keywords and builtins that need no note.
    const SKIP: &[&str] = &[
        "Function",
        "required",
        "covariant",
        "late",
        "final",
        "const",
        "extends",
        "super",
        "this",
        "new",
        "static",
        "get",
        "set",
        "operator",
        "external",
        "factory",
        "abstract",
    ];

    struct Cx {
        package: String,
        /// Library directory (`demo_lib`) to the id prefix of its entry file.
        libs: BTreeMap<String, String>,
        /// Type name to the libraries its links point to.
        refs: BTreeMap<String, BTreeSet<String>>,
        /// Identifiers that appear in types without a link.
        unlinked: BTreeSet<String>,
        /// Type parameter names on the page being read.
        tparams: BTreeSet<String>,
        /// The `Implementation` source of each member page, by (owner, name).
        member_decl: BTreeMap<(String, String), String>,
        /// The entry library's name: the owner of its top-level members.
        lib: String,
    }

    /// The type name and declaring library a link points to.
    fn link_target(href: &str, cx: &Cx) -> Option<(String, String)> {
        let path = href.split(['#', '?']).next()?;
        let segs: Vec<&str> = path.split('/').collect();
        let file = segs.last()?.strip_suffix(".html")?;
        let dir = *segs.get(segs.len().checked_sub(2)?)?;
        let external = path.starts_with("http://") || path.starts_with("https://");
        // Classes, mixins and extension types are `Name-kind.html`; enums, extensions and
        // typedefs are written as a bare `Name.html`. A bare name is a type only when it sits in
        // a library directory (or dart:), never in a member's directory (`Repo/find.html`).
        let name = match file.split_once('-') {
            Some((name, kind)) => {
                if !matches!(
                    kind,
                    "class" | "enum" | "mixin" | "extension" | "extension-type" | "typedef"
                ) {
                    return None;
                }
                name
            }
            None => {
                let in_lib = cx.libs.contains_key(dir) || dir.starts_with("dart-");
                if !in_lib || (external && !dir.starts_with("dart-")) {
                    return None;
                }
                file
            }
        };
        let lib = if external {
            if let Some(core) = dir.strip_prefix("dart-") {
                format!("dart:{core}")
            } else {
                let rest = path.split("/documentation/").nth(1)?;
                let pkg = rest.split('/').next()?;
                format!("package:{pkg}/{dir}.dart")
            }
        } else if let Some(own) = cx.libs.get(dir) {
            own.clone()
        } else {
            format!("package:{dir}/{dir}.dart")
        };
        Some((name.to_string(), lib))
    }

    fn idents(s: &str) -> Vec<String> {
        s.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
            .filter(|w| !w.is_empty() && !w.starts_with(|c: char| c.is_ascii_digit()))
            .map(String::from)
            .collect()
    }

    /// Text of a type, recording where its links lead and which names are not linked.
    fn type_text(e: ElementRef, cx: &mut Cx) -> String {
        for a in e.select(&sel("a")) {
            if let Some((n, l)) = a.value().attr("href").and_then(|h| link_target(h, cx)) {
                cx.refs.entry(n).or_default().insert(l);
            }
        }
        for node in e.descendants() {
            let Some(t) = node.value().as_text() else {
                continue;
            };
            // Parameter names of a function type are not types.
            let named = node.ancestors().any(|x| {
                x.value().as_element().is_some_and(|el| {
                    el.attr("class")
                        .is_some_and(|c| c.contains("parameter-name"))
                })
            });
            let linked = node
                .ancestors()
                .any(|x| x.value().as_element().is_some_and(|el| el.name() == "a"));
            if !linked && !named {
                cx.unlinked.extend(idents(t));
            }
        }
        text(e)
            .trim_start_matches(['\u{2190}', '\u{2192}', '\u{2194}'])
            .trim()
            .to_string()
    }

    /// Feature badges of a row: `.feature` spans, or the text of a `.features` block that has
    /// none (dartdoc writes `factory` as `<div class="constructor-modifier features">factory`).
    fn features(dt: ElementRef, dd: Option<ElementRef>) -> Vec<String> {
        let blocks = sel(".features");
        let badge = sel(".feature");
        let mut v = vec![];
        for row in std::iter::once(dt).chain(dd) {
            for block in row.select(&blocks) {
                let spans: Vec<String> = block.select(&badge).map(text).collect();
                if spans.is_empty() {
                    v.push(text(block));
                } else {
                    v.extend(spans);
                }
            }
        }
        v
    }

    /// Whether a dartdoc row or its name is marked deprecated (`span.name.deprecated`).
    fn is_deprecated(dt: ElementRef) -> bool {
        has_class(&dt, "deprecated") || dt.select(&sel(".deprecated")).next().is_some()
    }

    /// The summary of a member: its `dd` without the feature badges, the "available on" line of
    /// an extension member and the signature shown under an enum value.
    fn summary(dd: Option<ElementRef>) -> Option<String> {
        let dd = dd?;
        let mut out = String::new();
        for n in dd.children() {
            match n.value() {
                Node::Text(t) => out.push_str(t),
                Node::Element(_) => {
                    if let Some(c) = ElementRef::wrap(n) {
                        let skip = has_class(&c, "features")
                            || has_class(&c, "from-extension")
                            || c.select(&sel(".signature")).next().is_some();
                        if !skip {
                            out.push_str(&c.text().collect::<String>());
                        }
                    }
                }
                _ => {}
            }
        }
        let out = norm(&out);
        (!out.is_empty()).then_some(out)
    }

    fn doc_lines(s: &str) -> String {
        s.lines()
            .map(|l| format!("/// {l}").trim_end().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The parameters of a signature in document order. dartdoc writes the braces of named and
    /// optional parameters as text between the `span.parameter` elements, so the walk tracks
    /// them as it goes.
    fn params(sig: ElementRef, cx: &mut Cx) -> Vec<Value> {
        let (mut named, mut optional) = (false, false);
        let mut out = vec![];
        for n in sig.descendants() {
            // Inside a type or return type, braces belong to a function type.
            let in_type = n.ancestors().any(|x| {
                x.value()
                    .as_element()
                    .and_then(|el| el.attr("class"))
                    .is_some_and(|c| {
                        c.split_whitespace()
                            .any(|k| matches!(k, "type-annotation" | "returntype"))
                    })
            });
            match n.value() {
                Node::Text(t) => {
                    if in_type {
                        continue;
                    }
                    named = (named || t.contains('{')) && !t.contains('}');
                    optional = (optional || t.contains('[')) && !t.contains(']');
                }
                Node::Element(_) => {
                    let Some(p) = ElementRef::wrap(n) else {
                        continue;
                    };
                    if !has_class(&p, "parameter") || has_class(&p, "returntype") || in_type {
                        continue;
                    }
                    let Some(name) = p.select(&sel(".parameter-name")).next().map(text) else {
                        continue;
                    };
                    let required = text(p).starts_with("required ");
                    let kind = match (named, optional, required) {
                        (true, _, true) => "requiredNamed",
                        (true, _, false) => "optionalNamed",
                        (false, true, _) => "optionalPositional",
                        _ => "requiredPositional",
                    };
                    let mut o = Obj::new();
                    o.insert("name".into(), json!(name));
                    o.insert("kind".into(), json!(kind));
                    if let Some(t) = p.select(&sel(".type-annotation")).next() {
                        o.insert("type".into(), json!(type_text(t, cx)));
                    }
                    let default = p
                        .select(&sel(".default-value"))
                        .next()
                        .map(text)
                        .or_else(|| text(p).split_once(" = ").map(|(_, d)| d.to_string()));
                    if let Some(d) = default {
                        o.insert("default".into(), json!(d.trim_start_matches('=').trim()));
                    }
                    out.push(Value::Object(o));
                }
                _ => {}
            }
        }
        out
    }

    /// The members of one `<dt>`: kind, then the dump object.
    #[derive(PartialEq)]
    enum Member {
        Constructor,
        Method,
        Getter,
        Setter,
        /// A getter and its setter, which the summary row shows as one `↔` property.
        Pair,
        Field,
        Constant,
    }

    /// Whether a member's declaration has `kw name` as two words (`get name`, `set name(`).
    fn declares(decl: &str, kw: &str, name: &str) -> bool {
        let words: Vec<&str> = decl
            .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
            .filter(|w| !w.is_empty())
            .collect();
        words.windows(2).any(|w| w[0] == kw && w[1] == name)
    }

    /// The parameter name in a setter declaration (`set name(Type value);`).
    fn setter_param(decl: &str, name: &str) -> Option<String> {
        let flat = decl.split_whitespace().collect::<Vec<_>>().join(" ");
        let head = format!("set {name}(");
        let at = flat.find(&head)? + head.len();
        let mut depth = 1usize;
        let mut end = None;
        for (i, c) in flat[at..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(at + i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let inner = &flat[at..end?];
        let last: String = inner
            .chars()
            .rev()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        (!last.is_empty()).then_some(last)
    }

    /// The setter that a getter-and-setter pair declares: the getter's type, one parameter.
    fn pair_setter(g: &Obj) -> Obj {
        let mut o = Obj::new();
        o.insert("name".into(), g.get("name").cloned().unwrap_or(json!("")));
        let mut p = json!({"name": "value", "kind": "requiredPositional"});
        if let Some(t) = g.get("returnType") {
            p["type"] = t.clone();
        }
        o.insert("parameters".into(), json!([p]));
        for key in ["static", "declaredIn"] {
            if let Some(v) = g.get(key) {
                o.insert(key.into(), v.clone());
            }
        }
        o
    }

    fn member(
        sec: &str,
        dt: ElementRef,
        dd: Option<ElementRef>,
        owner: &str,
        cx: &mut Cx,
    ) -> Option<(Member, Obj)> {
        // Inherited members and members an extension provides belong to another declaration.
        let borrowed = dd.is_some_and(|d| {
            has_class(&d, "inherited") || d.select(&sel(".from-extension")).next().is_some()
        });
        if has_class(&dt, "inherited") || borrowed {
            return None;
        }
        let feats = features(dt, dd);
        let id = dt.value().attr("id").unwrap_or("");
        let name_el = dt.select(&sel(".name")).next()?;
        let shown = text(name_el);
        // A method with type parameters has two signatures: `<R extends Object>` then the
        // parameter list. The parameters are in the one that has them (or the only one).
        // Signatures nested in a type (`Map<K, T>`) are not the member's own signature.
        let sigs: Vec<ElementRef> = dt
            .select(&sel(".signature"))
            .filter(|s| {
                !s.ancestors()
                    .filter_map(ElementRef::wrap)
                    .any(|a| has_class(&a, "signature"))
            })
            .collect();
        let sig = sigs
            .iter()
            .copied()
            .find(|s| text(*s).starts_with('(') || s.select(&sel(".parameter")).next().is_some())
            .or_else(|| sigs.last().copied());
        let generic = sigs.iter().copied().find(|s| text(*s).starts_with('<'));
        let ret = dt
            .select(&sel(".returntype"))
            .next()
            .map(|r| type_text(r, cx));
        let is_static = sec.starts_with("static") || feats.iter().any(|f| f == "static");
        let mut o = Obj::new();
        // dartdoc marks a read-only property with an arrow (U+2192) and a read-write one with a
        // double arrow (U+2194). A final field is read-only too, so `final` keeps it a field.
        let arrow_mark = sig.and_then(|s| text(s).chars().next());
        let is_final = feats.iter().any(|f| f == "final");
        // The summary row cannot tell a field from a getter with a setter (both `↔`), nor a
        // `const` from a getter (both `→`). The member's own page declares which it is.
        let decl = cx
            .member_decl
            .get(&(owner.to_string(), shown.clone()))
            .cloned();
        let declares_get = decl.as_deref().is_some_and(|d| declares(d, "get", &shown));
        let kind = match sec {
            "constructors" => Member::Constructor,
            "constants" | "values" => Member::Constant,
            s if s.ends_with("properties") => {
                if is_final {
                    Member::Field
                } else if arrow_mark == Some('\u{2190}') || feats.iter().any(|f| f == "no getter") {
                    Member::Setter
                } else if arrow_mark == Some('\u{2194}') {
                    if declares_get {
                        Member::Pair
                    } else {
                        Member::Field
                    }
                } else if arrow_mark == Some('\u{2192}') && (decl.is_none() || declares_get) {
                    Member::Getter
                } else {
                    Member::Field
                }
            }
            _ => Member::Method,
        };
        let name = match kind {
            Member::Constructor => id.rsplit('.').next().unwrap_or("new").to_string(),
            _ => shown.trim_start_matches("operator ").trim().to_string(),
        };
        o.insert("name".into(), json!(name));
        // Properties and constants spell their type after an arrow in the signature itself.
        let arrow = sig
            .filter(|_| {
                matches!(
                    kind,
                    Member::Getter
                        | Member::Setter
                        | Member::Pair
                        | Member::Field
                        | Member::Constant
                )
            })
            .map(|s| type_text(s, cx))
            .filter(|t| !t.is_empty());
        if let Some(d) = summary(dd) {
            o.insert("doc".into(), json!(doc_lines(&d)));
        }
        if is_deprecated(dt) || feats.iter().any(|f| f == "deprecated") {
            o.insert("deprecated".into(), json!(true));
        }
        let anns: Vec<&String> = feats
            .iter()
            .filter(|f| matches!(f.as_str(), "protected" | "visibleForTesting" | "internal"))
            .collect();
        if !anns.is_empty() {
            o.insert("annotations".into(), json!(anns));
        }
        if let Some(g) = generic {
            let tps = type_params_in(g, ".type-parameter");
            if !tps.is_empty() {
                o.insert("typeParameters".into(), Value::Array(tps));
            }
        }
        if is_static {
            o.insert("static".into(), json!(true));
        }
        if feats.iter().any(|f| f == "abstract") {
            o.insert("abstract".into(), json!(true));
        }
        match kind {
            Member::Setter => {
                let pname = decl
                    .as_deref()
                    .and_then(|d| setter_param(d, &name))
                    .unwrap_or_else(|| "value".to_string());
                let mut p = json!({"name": pname, "kind": "requiredPositional"});
                if let Some(t) = &arrow {
                    p["type"] = json!(t);
                }
                o.insert("parameters".into(), json!([p]));
            }
            Member::Constructor | Member::Method | Member::Getter | Member::Pair => {
                let ps = sig.map(|s| params(s, cx)).unwrap_or_default();
                o.insert("parameters".into(), Value::Array(ps));
                let returns = if kind == Member::Constructor {
                    Some(owner.to_string())
                } else {
                    ret.or(arrow)
                };
                if let Some(r) = returns {
                    o.insert("returnType".into(), json!(r));
                }
                if kind == Member::Constructor {
                    let ck = if feats.iter().any(|f| f == "factory") {
                        "factory"
                    } else {
                        "generative"
                    };
                    o.insert("ctorKind".into(), json!(ck));
                }
            }
            Member::Field | Member::Constant => {
                let full = arrow.unwrap_or_default();
                let (ty, init) = match full.split_once(" = ") {
                    Some((t, i)) => (t.to_string(), Some(i.to_string())),
                    None => (full, None),
                };
                let ty = ty.trim_start_matches("const ").trim().to_string();
                if !ty.is_empty() {
                    o.insert("type".into(), json!(ty));
                }
                if let Some(i) = init {
                    o.insert("initializer".into(), json!(i));
                }
                if kind == Member::Constant {
                    o.insert("const".into(), json!(true));
                    o.insert("static".into(), json!(true));
                }
                for (badge, key) in [("final", "final"), ("late", "late")] {
                    if feats.iter().any(|f| f == badge) {
                        o.insert(key.into(), json!(true));
                    }
                }
            }
        }
        Some((kind, o))
    }

    fn rows<'a>(section: ElementRef<'a>) -> Vec<(ElementRef<'a>, Option<ElementRef<'a>>)> {
        let mut out = vec![];
        for dt in section.select(&sel("dt")) {
            let dd = dt
                .next_siblings()
                .filter_map(ElementRef::wrap)
                .find(|s| s.value().name() == "dd");
            out.push((dt, dd));
        }
        out
    }

    fn arr(o: &mut Obj, key: &str, v: Obj) {
        let slot = o.entry(key.to_string()).or_insert_with(|| json!([]));
        if let Some(a) = slot.as_array_mut() {
            a.push(Value::Object(v));
        }
    }

    /// What a page is: the library, one declaration with its kind, a member's own page, or a
    /// typedef (the library page already gives the typedef, so its page is not read).
    enum Page {
        Library {
            name: String,
            dir: String,
            entry: Option<String>,
        },
        Decl {
            kind: String,
            name: String,
            library: String,
        },
        /// A member's page. Its `Implementation` source is the declaration, which carries the
        /// annotations (`@visibleForTesting`, `@internal`, `@Deprecated(...)`) and the `factory`
        /// keyword that the summary rows leave out. `owner` is the class, mixin, enum, extension
        /// or, for a top-level member, the library.
        Member {
            owner: String,
            name: String,
            source: String,
        },
        Typedef,
    }

    /// Drops `<...>` (type arguments and bounds) from a heading.
    fn strip_generics(s: &str) -> String {
        let mut out = String::new();
        let mut depth = 0usize;
        for c in s.chars() {
            match c {
                '<' => depth += 1,
                '>' => depth = depth.saturating_sub(1),
                _ if depth == 0 => out.push(c),
                _ => {}
            }
        }
        norm(&out)
    }

    /// Annotations written before a declaration in its source, without the `@` and with their
    /// arguments (`Deprecated('use x')`), plus whether it is a `factory`.
    fn leading_annotations(src: &str) -> (Vec<String>, bool) {
        let mut rest = src.trim_start();
        let mut anns = vec![];
        while let Some(after_at) = rest.strip_prefix('@') {
            let name_end = after_at
                .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                .unwrap_or(after_at.len());
            let mut ann = after_at[..name_end].to_string();
            rest = after_at[name_end..].trim_start();
            if rest.starts_with('(') {
                let mut depth = 0usize;
                let mut end = rest.len();
                for (i, c) in rest.char_indices() {
                    match c {
                        '(' => depth += 1,
                        ')' => {
                            depth -= 1;
                            if depth == 0 {
                                end = i + 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                ann.push_str(&rest[..end]);
                rest = rest[end..].trim_start();
            }
            if !ann.is_empty() {
                anns.push(ann);
            }
        }
        let factory = rest.split_whitespace().next() == Some("factory");
        (anns, factory)
    }

    fn classify(doc: &Html) -> Option<Page> {
        let main = doc.select(&sel("#dartdoc-main-content")).next()?;
        let dir = main
            .value()
            .attr("data-below-sidebar")
            .and_then(|a| a.split('/').next())
            .unwrap_or("")
            .to_string();
        let h1 = main.select(&sel("h1")).next()?;
        let span = h1.select(&sel("span")).next()?;
        let class = span.value().attr("class").unwrap_or("");
        let kind = class
            .split_whitespace()
            .find_map(|c| c.strip_prefix("kind-"))?;
        let raw_span: String = span.text().collect();
        let raw_h1: String = h1.text().collect();
        let after = raw_h1
            .split_once(raw_span.as_str())
            .map(|(_, a)| a)
            .unwrap_or("");
        let heading = strip_generics(&raw_span);
        if kind == "library" {
            let entry = doc
                .select(&sel(".self-crumb"))
                .next()
                .map(text)
                .filter(|e| e.ends_with(".dart"));
            return Some(Page::Library {
                name: heading,
                dir,
                entry,
            });
        }
        let desc = doc
            .select(&sel("meta[name=description]"))
            .next()
            .and_then(|m| m.value().attr("content"))
            .unwrap_or("");
        let library = desc
            .split(" from the ")
            .nth(1)
            .and_then(|r| r.split(" library").next())
            .unwrap_or(&dir)
            .to_string();
        let word = norm(after);
        let decl = if word.contains("extension type") {
            Some("extension-type")
        } else if word.contains("extension") {
            Some("extension")
        } else if word.contains("enum") {
            Some("enum")
        } else if word.contains("typedef") {
            Some("typedef")
        } else if word.contains("class") {
            Some("class")
        } else if word.contains("mixin") {
            Some("mixin")
        } else {
            None
        };
        let is_decl = matches!(
            kind,
            "class" | "enum" | "mixin" | "extension" | "extension-type" | "typedef"
        );
        if is_decl {
            return match decl.unwrap_or(kind) {
                "typedef" => Some(Page::Typedef),
                k => Some(Page::Decl {
                    kind: k.to_string(),
                    name: heading,
                    library,
                }),
            };
        }
        // A member: `Owner.name` (constructors) or `name`; its owner is named in the description.
        let owner = desc
            .split(" from Class ")
            .nth(1)
            .or_else(|| desc.split(" from the ").nth(1))
            .and_then(|r| r.split_whitespace().next())
            .unwrap_or(&library)
            .to_string();
        let name = strip_generics(&raw_span);
        let name = name
            .strip_prefix("operator ")
            .map(str::to_string)
            .unwrap_or_else(|| name.rsplit('.').next().unwrap_or("").to_string());
        let source = main
            .select(&sel("pre"))
            .next()
            .map(|p| p.text().collect::<String>())
            .unwrap_or_default();
        Some(Page::Member {
            owner,
            name,
            source,
        })
    }

    fn type_params(main: ElementRef) -> Vec<Value> {
        type_params_in(main, "h1 .type-parameter")
    }

    /// The type parameters under `scope` (`h1` of a declaration, or a member's signature).
    fn type_params_in(main: ElementRef, scope: &str) -> Vec<Value> {
        main.select(&sel(scope))
            // A bound names its own type parameters inside the outer span; those are not new.
            .filter(|p| {
                !p.ancestors()
                    .filter_map(ElementRef::wrap)
                    .any(|a| has_class(&a, "type-parameter"))
            })
            .map(|p| {
                let t = text(p);
                let (name, bound) = match t.split_once(" extends ") {
                    Some((n, b)) => (n.to_string(), Some(b.to_string())),
                    None => (t, None),
                };
                match bound {
                    Some(b) => json!({"name": name, "bound": b}),
                    None => json!({"name": name}),
                }
            })
            .collect()
    }

    fn decl_page(doc: &Html, kind: &str, name: &str, cx: &mut Cx) -> Option<(&'static str, Obj)> {
        let main = doc.select(&sel("#dartdoc-main-content")).next()?;
        let section = match kind {
            "class" => "classes",
            "mixin" => "mixins",
            "enum" => "enums",
            "extension" => "extensions",
            "extension-type" => "extensionTypes",
            _ => return None,
        };
        cx.tparams = type_params(main)
            .iter()
            .filter_map(|t| t.get("name").and_then(Value::as_str).map(String::from))
            .collect();
        let mut o = Obj::new();
        o.insert("name".into(), json!(name));
        o.insert("kind".into(), json!(kind));
        let paras = sel("p, pre");
        let docs: Vec<String> = main
            .select(&sel("section.desc"))
            .flat_map(|d| {
                d.select(&paras)
                    .map(|p| p.text().collect::<String>())
                    .collect::<Vec<_>>()
            })
            .map(|p| p.trim().to_string())
            .collect();
        if !docs.is_empty() {
            o.insert("doc".into(), json!(doc_lines(&docs.join("\n\n"))));
        }
        for f in main.select(&sel("h1 a.feature")) {
            let key = match text(f).as_str() {
                "abstract" => "abstract",
                "interface" => "interface",
                "base" => "base",
                "final" => "final",
                "sealed" => "sealed",
                "mixin" => "mixinClass",
                _ => continue,
            };
            o.insert(key.into(), json!(true));
        }
        let tps = type_params(main);
        if !tps.is_empty() {
            o.insert("typeParameters".into(), Value::Array(tps));
        }
        for dt in main.select(&sel("dt")) {
            if dt.value().attr("id").is_some() {
                continue;
            }
            let Some(dd) = dt
                .next_siblings()
                .filter_map(ElementRef::wrap)
                .find(|s| s.value().name() == "dd")
            else {
                continue;
            };
            let key = match text(dt).as_str() {
                "Implemented types" => "implements",
                "Mixed in types" => "mixins",
                "Superclass constraints" => "on",
                "Inheritance" => "extends",
                _ => continue,
            };
            let items: Vec<String> = dd.select(&sel("li")).map(|l| type_text(l, cx)).collect();
            if key == "extends" {
                // The chain runs from Object down to this type.
                if items.len() >= 3 {
                    o.insert(key.into(), json!(items[items.len() - 2]));
                }
            } else {
                o.insert(key.into(), json!(items));
            }
        }
        let is_enum = kind == "enum";
        for s in main.select(&sel("section.summary")) {
            let Some(sec) = s.value().attr("id") else {
                continue;
            };
            for (dt, dd) in rows(s) {
                let Some((m, mo)) = member(sec, dt, dd, name, cx) else {
                    continue;
                };
                let n = mo
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let enum_value = is_enum
                    && m == Member::Constant
                    && mo.get("type").and_then(Value::as_str) == Some(name);
                match m {
                    Member::Constructor => arr(&mut o, "constructors", mo),
                    Member::Method => arr(&mut o, "methods", mo),
                    Member::Getter => arr(&mut o, "getters", mo),
                    Member::Setter => arr(&mut o, "setters", mo),
                    Member::Pair => {
                        arr(&mut o, "setters", pair_setter(&mo));
                        arr(&mut o, "getters", mo);
                    }
                    Member::Field => arr(&mut o, "fields", mo),
                    Member::Constant if enum_value => {
                        // The constant keeps its docs (`doc`, `deprecated`, `annotations`).
                        let mut c = Obj::new();
                        c.insert("name".into(), json!(n));
                        for key in ["doc", "deprecated", "annotations"] {
                            if let Some(v) = mo.get(key) {
                                c.insert(key.into(), v.clone());
                            }
                        }
                        let slot = o
                            .entry("constants".to_string())
                            .or_insert_with(|| json!([]));
                        if let Some(a) = slot.as_array_mut() {
                            a.push(Value::Object(c));
                        }
                    }
                    Member::Constant => arr(&mut o, "fields", mo),
                }
            }
        }
        Some((section, o))
    }

    fn library_page(doc: &Html, root: &mut Obj, prefix: &str, cx: &mut Cx) {
        let Some(main) = doc.select(&sel("#dartdoc-main-content")).next() else {
            return;
        };
        for s in main.select(&sel("section.summary")) {
            let Some(sec) = s.value().attr("id") else {
                continue;
            };
            for (dt, dd) in rows(s) {
                match sec {
                    "functions" | "properties" | "constants" => {
                        let class = if sec == "functions" {
                            "instance-methods"
                        } else {
                            sec
                        };
                        let class = if sec == "properties" {
                            "instance-properties"
                        } else {
                            class
                        };
                        let lib = cx.lib.clone();
                        let Some((m, mut mo)) = member(class, dt, dd, &lib, cx) else {
                            continue;
                        };
                        mo.remove("static");
                        mo.insert("declaredIn".into(), json!(prefix));
                        match m {
                            Member::Method => arr(root, "functions", mo),
                            Member::Getter => arr(root, "getters", mo),
                            Member::Setter => arr(root, "setters", mo),
                            Member::Pair => {
                                arr(root, "setters", pair_setter(&mo));
                                arr(root, "getters", mo);
                            }
                            _ => arr(root, "variables", mo),
                        }
                    }
                    "typedefs" => {
                        let Some(n) = dt.select(&sel(".name")).next().map(text) else {
                            continue;
                        };
                        let sig = dt
                            .select(&sel(".signature"))
                            .next()
                            .map(|e| type_text(e, cx))
                            .unwrap_or_default();
                        let mut o = Obj::new();
                        o.insert("name".into(), json!(n));
                        o.insert(
                            "aliasedType".into(),
                            json!(sig.trim_start_matches('=').trim()),
                        );
                        if let Some(d) = summary(dd) {
                            o.insert("doc".into(), json!(doc_lines(&d)));
                        }
                        arr(root, "typedefs", o);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Puts the annotations and the `factory` keyword that a member's own page declares onto the
    /// member. Class members are keyed by their class, top-level ones by the library.
    fn attach_member_source(
        root: &mut Obj,
        src: &BTreeMap<(String, String), (Vec<String>, bool)>,
        lib: &str,
    ) {
        for list in ["classes", "mixins", "enums", "extensions", "extensionTypes"] {
            let Some(decls) = root.get_mut(list).and_then(Value::as_array_mut) else {
                continue;
            };
            for d in decls.iter_mut() {
                let Some(owner) = d.get("name").and_then(Value::as_str).map(String::from) else {
                    continue;
                };
                let Some(d) = d.as_object_mut() else {
                    continue;
                };
                for members in ["constructors", "methods", "getters", "setters", "fields"] {
                    let Some(ms) = d.get_mut(members).and_then(Value::as_array_mut) else {
                        continue;
                    };
                    for m in ms.iter_mut() {
                        apply_member_source(m, src, &owner, members == "constructors");
                    }
                }
            }
        }
        for members in ["functions", "getters", "setters", "variables"] {
            let Some(ms) = root.get_mut(members).and_then(Value::as_array_mut) else {
                continue;
            };
            for m in ms.iter_mut() {
                apply_member_source(m, src, lib, false);
            }
        }
    }

    fn apply_member_source(
        m: &mut Value,
        src: &BTreeMap<(String, String), (Vec<String>, bool)>,
        owner: &str,
        ctor: bool,
    ) {
        let Some(m) = m.as_object_mut() else {
            return;
        };
        let Some(name) = m.get("name").and_then(Value::as_str).map(String::from) else {
            return;
        };
        let Some((anns, factory)) = src.get(&(owner.to_string(), name)) else {
            return;
        };
        if !anns.is_empty() {
            let slot = m.entry("annotations").or_insert_with(|| json!([]));
            if let Some(a) = slot.as_array_mut() {
                for ann in anns {
                    if !a.contains(&json!(ann)) {
                        a.push(json!(ann));
                    }
                }
            }
        }
        if ctor && *factory {
            m.insert("ctorKind".into(), json!("factory"));
        }
    }

    pub(super) fn dump(pages: &[&str]) -> Result<(Value, Vec<Unresolved>)> {
        if pages.is_empty() {
            bail!("no dart HTML pages given");
        }
        let docs: Vec<Html> = pages.iter().map(|p| Html::parse_document(p)).collect();
        let package = docs
            .iter()
            .find_map(|d| d.select(&sel(".package-name")).next().map(text))
            .filter(|p| !p.is_empty())
            .ok_or_else(|| anyhow!("dart HTML pages name no package (dartdoc layout)"))?;
        let kinds: Vec<Option<Page>> = docs.iter().map(classify).collect();
        let mut notes = vec![];
        // The entry library: the one named like the package, else the first library page.
        let mut libraries: Vec<(&String, &String, &Option<String>)> = kinds
            .iter()
            .filter_map(|k| match k {
                Some(Page::Library { name, dir, entry }) => Some((name, dir, entry)),
                _ => None,
            })
            .collect();
        libraries.sort_by_key(|(n, _, _)| **n != package);
        let Some((lib_name, lib_dir, entry)) = libraries.first().copied() else {
            bail!("no dartdoc library page (<library>/index.html) among the inputs");
        };
        let entry_file = entry.clone().unwrap_or_else(|| format!("{lib_name}.dart"));
        let prefix = format!("package:{package}/{entry_file}");
        let mut cx = Cx {
            package: package.clone(),
            libs: BTreeMap::new(),
            refs: BTreeMap::new(),
            unlinked: BTreeSet::new(),
            tparams: BTreeSet::new(),
            member_decl: BTreeMap::new(),
            lib: lib_name.clone(),
        };
        for (n, d, _) in &libraries {
            if *n == lib_name {
                cx.libs.insert((*d).clone(), prefix.clone());
            } else {
                notes.push(Unresolved {
                    symbol: None,
                    reason: format!("library {n} skipped: one library per snapshot"),
                });
                cx.libs
                    .insert((*d).clone(), format!("package:{}/{}.dart", cx.package, n));
            }
        }
        let mut root = Obj::new();
        root.insert("package".into(), json!(package));
        root.insert("entry".into(), json!(format!("lib/{entry_file}")));
        root.insert("exports".into(), json!([]));
        // Member declarations first: a class or library page reads them while it is parsed.
        for page in kinds.iter().flatten() {
            if let Page::Member {
                owner,
                name,
                source,
            } = page
            {
                cx.member_decl
                    .entry((owner.clone(), name.clone()))
                    .or_insert_with(|| source.clone());
            }
        }
        // Member pages by (owner, name): the annotations and `factory` their source declares.
        let mut member_src: BTreeMap<(String, String), (Vec<String>, bool)> = BTreeMap::new();
        for (doc, kind) in docs.iter().zip(&kinds) {
            match kind {
                Some(Page::Library { dir, .. }) if dir == lib_dir => {
                    library_page(doc, &mut root, &prefix, &mut cx);
                }
                // dartdoc names a declaration's library by its `library` directive, which can differ from
                // the name of the library page (a file named `package_a.dart` may declare
                // `library other_name;`). With one library page among the inputs, its declarations
                // belong to it whatever the directive says.
                Some(Page::Decl {
                    kind,
                    name,
                    library,
                }) if library == lib_name || libraries.len() == 1 => {
                    if let Some((section, mut o)) = decl_page(doc, kind, name, &mut cx) {
                        o.insert("declaredIn".into(), json!(prefix));
                        o.insert("exportedAs".into(), json!(name));
                        arr(&mut root, section, o);
                    }
                }
                Some(Page::Member {
                    owner,
                    name,
                    source,
                }) => {
                    let (anns, factory) = leading_annotations(source);
                    member_src
                        .entry((owner.clone(), name.clone()))
                        .or_insert((anns, factory));
                }
                Some(Page::Decl { name, library, .. }) => notes.push(Unresolved {
                    symbol: None,
                    reason: format!("{name} skipped: it belongs to library {library}"),
                }),
                // Typedefs are read from the library page; a sidebar, search or 404 page has
                // no declaration to read.
                Some(Page::Library { .. } | Page::Typedef) | None => {}
            }
        }
        attach_member_source(&mut root, &member_src, lib_name);
        // Names the pages declare, to tell stubs and notes apart from real types.
        let declared: BTreeSet<String> = [
            "classes",
            "mixins",
            "enums",
            "extensions",
            "extensionTypes",
            "typedefs",
        ]
        .iter()
        .flat_map(|k| {
            root.get(*k)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|d| d.get("name").and_then(Value::as_str).map(String::from))
        })
        .collect();
        let mut tparams = cx.tparams.clone();
        tparams.extend(docs.iter().flat_map(|d| {
            d.select(&sel("h1 .type-parameter"))
                .filter_map(|p| text(p).split_whitespace().next().map(String::from))
                .collect::<Vec<_>>()
        }));
        let mut note_names = vec![];
        for n in &cx.unlinked {
            if declared.contains(n)
                || cx.refs.contains_key(n)
                || BUILTINS.contains(&n.as_str())
                || SKIP.contains(&n.as_str())
                || tparams.contains(n)
            {
                continue;
            }
            if n.starts_with('_') {
                let mut o = Obj::new();
                o.insert("name".into(), json!(n));
                o.insert("kind".into(), json!("class"));
                o.insert("exported".into(), json!(false));
                o.insert("declaredIn".into(), json!(prefix));
                for k in ["constructors", "methods", "getters", "setters", "fields"] {
                    o.insert(k.into(), json!([]));
                }
                arr(&mut root, "hidden", o);
                notes.push(Unresolved {
                    symbol: Some(format!("{prefix}#{n}")),
                    reason: "library-private type named by the public API; not documented, so only a stub".into(),
                });
            } else {
                note_names.push(n.clone());
            }
        }
        for n in note_names {
            notes.push(Unresolved {
                symbol: None,
                reason: format!(
                    "type `{n}` has no link in the docs: unexported in this package or a dependency; origin unknown"
                ),
            });
        }
        let mut referenced = Obj::new();
        for (n, libs) in &cx.refs {
            referenced.insert(n.clone(), json!(libs));
        }
        for n in ["classes", "hidden"] {
            for d in root.get(n).and_then(Value::as_array).into_iter().flatten() {
                if let Some(name) = d.get("name").and_then(Value::as_str) {
                    referenced
                        .entry(name.to_string())
                        .or_insert(json!([prefix]));
                }
            }
        }
        root.insert("referencedTypes".into(), Value::Object(referenced));
        Ok((Value::Object(root), notes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORE: &str =
        include_str!("../../../languages/dart/fixtures/samples/testcontainers_core.api.json");
    const FIX: &str =
        include_str!("../../../languages/dart/fixtures/samples/fixture-features.json");

    fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
        s.symbols
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("missing {id}"))
    }

    #[test]
    fn core_counts_and_order() {
        let s = adapt(CORE).unwrap();
        assert_eq!(s.language, "dart");
        assert_eq!(s.package, "testcontainers_core");
        let n = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
        assert_eq!(n(Kind::Package), 1);
        assert_eq!(n(Kind::Class), 42);
        assert_eq!(n(Kind::Enum), 1);
        assert_eq!(n(Kind::TypeAlias), 2);
        assert_eq!(n(Kind::Function), 19);
        assert!(s.symbols.windows(2).all(|w| w[0].id < w[1].id));
        assert_eq!(adapt(CORE).unwrap(), s);
        assert!(s.unresolved.is_empty());
    }

    #[test]
    fn core_fields_not_duplicated_by_accessors() {
        let s = adapt(CORE).unwrap();
        let id = "package:testcontainers_core/testcontainers_core.dart#BytesTransferable";
        let c = get(&s, id);
        assert_eq!(c.kind, Kind::Class);
        assert_eq!(c.visibility, Visibility::Public);
        assert_eq!(c.supertypes[0].relation, "extends");
        // `Transferable` is cut from the truncated sample, so it cannot resolve.
        assert_eq!(c.supertypes[0].ty.origin, Origin::Unknown);
        assert!(c.docs.as_ref().unwrap().starts_with("Wraps raw bytes"));
        assert!(
            s.symbols
                .iter()
                .any(|x| x.annotations.iter().any(|a| a == "immutable"))
        );
        let f = get(&s, &format!("{id}.bytes"));
        assert_eq!(f.kind, Kind::Field);
        assert_eq!(f.ty.as_ref().unwrap().text, "Uint8List");
        assert_eq!(f.ty.as_ref().unwrap().origin, Origin::Builtin);
        assert_eq!(f.ty.as_ref().unwrap().nullable, Some(false));
        assert!(f.modifiers.contains(&"final".to_string()));
        assert_eq!(
            s.symbols
                .iter()
                .filter(|x| x.name == "bytes" && x.parent.as_deref() == Some(id))
                .count(),
            1
        );
        let ctor = get(&s, &format!("{id}.new"));
        assert_eq!(ctor.kind, Kind::Constructor);
        assert_eq!(ctor.signature.as_ref().unwrap().params[0].name, "bytes");
    }

    #[test]
    fn core_method_type_param_is_type_param() {
        let s = adapt(CORE).unwrap();
        let m = get(
            &s,
            "package:testcontainers_core/testcontainers_core.dart#DockerContainer.use",
        );
        assert_eq!(m.type_params[0].name, "T");
        let ret = m.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(ret.text, "Future<T>");
        assert_eq!(ret.args[0].origin, Origin::TypeParam);
        assert_eq!(ret.args[0].target, None);
    }

    #[test]
    fn core_undeclared_refs_stay_unknown_and_builtin_stays_builtin() {
        let s = adapt(CORE).unwrap();
        // `WaitStrategy` is referenced but not in the dump, and the dump does not name its
        // library, so it must not be guessed as Internal or External.
        let c = get(
            &s,
            "package:testcontainers_core/testcontainers_core.dart#CompositeWaitStrategy",
        );
        let sup = &c.supertypes[0].ty;
        assert_eq!(
            (sup.text.as_str(), sup.origin, sup.target.clone()),
            ("WaitStrategy", Origin::Unknown, None)
        );
        let f = get(
            &s,
            "package:testcontainers_core/testcontainers_core.dart#BytesTransferable.bytes",
        );
        assert_eq!(f.ty.as_ref().unwrap().origin, Origin::Builtin);
    }

    #[test]
    fn core_static_const_and_toplevel() {
        let s = adapt(CORE).unwrap();
        let c = s
            .symbols
            .iter()
            .find(|x| x.name == "continueStatuses")
            .unwrap();
        assert_eq!(c.kind, Kind::Constant);
        assert_eq!(c.value.as_deref(), Some("{'created', 'restarting'}"));
        let g = get(
            &s,
            "package:testcontainers_core/testcontainers_core.dart#labelLang",
        );
        assert_eq!(g.kind, Kind::Property);
        assert_eq!(g.ext["topLevelVariable"], json!(true));
        let t = s
            .symbols
            .iter()
            .find(|x| x.kind == Kind::TypeAlias && x.name == "DockerAuthInfo")
            .unwrap();
        assert!(t.ty.as_ref().unwrap().text.starts_with("({String password"));
    }

    #[test]
    fn fixture_class_fully_checked() {
        let s = adapt(FIX).unwrap();
        let a = get(&s, "package:fx/fx.dart#A");
        assert_eq!(a.type_params.len(), 2);
        assert_eq!(a.type_params[0].bounds[0].text, "num");
        assert!(a.type_params[1].bounds.is_empty());
        let d = a.deprecated.as_ref().unwrap();
        assert_eq!(d.message.as_deref(), Some("use B"));
        assert_eq!(a.docs.as_deref(), Some("Doc."));
        assert_eq!(a.supertypes[0].relation, "implements");
        assert_eq!(a.supertypes[0].ty.args[0].text, "A<T, U>");
        assert_eq!(a.supertypes[0].ty.args[0].origin, Origin::Internal);
        // `T` and `U` are the class's own parameters, nested inside `A<T, U>`.
        assert_eq!(a.supertypes[0].ty.args[0].args[0].origin, Origin::TypeParam);
        assert_eq!(a.supertypes[0].ty.args[0].args[1].origin, Origin::TypeParam);
        assert_eq!(a.supertypes[1].relation, "with");
        assert_eq!(a.ext["declaredIn"], json!("package:fx/src/a.dart"));
        // field/getter/setter dedupe
        assert_eq!(get(&s, "package:fx/fx.dart#A.z").kind, Kind::Field);
        assert!(!s.symbols.iter().any(|x| x.id == "package:fx/fx.dart#A.z="));
        let g = get(&s, "package:fx/fx.dart#A.g");
        assert_eq!(g.kind, Kind::Property);
        assert!(
            get(&s, "package:fx/fx.dart#A.g=")
                .modifiers
                .contains(&"set".to_string())
        );
        assert_eq!(get(&s, "package:fx/fx.dart#A.k").kind, Kind::Constant);
        // constructor with all param kinds
        let c = get(&s, "package:fx/fx.dart#A.new");
        let p = &c.signature.as_ref().unwrap().params;
        assert_eq!((p[0].kind, p[0].optional), (ParamKind::Positional, false));
        assert_eq!((p[1].kind, p[1].optional), (ParamKind::KeywordOnly, false));
        assert_eq!(
            (p[2].kind, p[2].optional, p[2].default.as_deref()),
            (ParamKind::KeywordOnly, true, Some("3"))
        );
        assert_eq!(c.ext["paramFlags"]["x"], json!(["initializingFormal"]));
        let n = get(&s, "package:fx/fx.dart#A.named");
        let q = &n.signature.as_ref().unwrap().params[0];
        assert_eq!(
            (
                q.optional,
                q.default.as_deref(),
                q.ty.as_ref().unwrap().nullable
            ),
            (true, Some("4"), Some(true))
        );
        assert!(
            get(&s, "package:fx/fx.dart#A.f")
                .modifiers
                .contains(&"factory".to_string())
        );
        assert_eq!(
            get(&s, "package:fx/fx.dart#S.new").ext["implicit"],
            json!(true)
        );
    }

    #[test]
    fn fixture_function_method_and_visibility() {
        let s = adapt(FIX).unwrap();
        let go = get(&s, "package:fx/fx.dart#A.go");
        assert!(go.modifiers.contains(&"async".to_string()));
        assert_eq!(go.type_params[0].bounds[0].text, "T");
        // the bound and the return type name the enclosing class's `T`
        assert_eq!(go.type_params[0].bounds[0].origin, Origin::TypeParam);
        let sig = go.signature.as_ref().unwrap();
        let ret = &sig.returns.as_ref().unwrap().args[0].args[0];
        assert_eq!((ret.text.as_str(), ret.origin), ("T", Origin::TypeParam));
        assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::TypeParam);
        assert_eq!(sig.params[1].ty.as_ref().unwrap().text, "String?");
        assert!(sig.params[1].optional);
        let top = get(&s, "package:fx/fx.dart#top");
        assert_eq!(top.kind, Kind::Function);
        assert!(top.modifiers.is_empty());
        let h = get(&s, "package:fx/fx.dart#A.hidden");
        assert!(h.internal);
        assert_eq!(h.visibility, Visibility::Public);
    }

    #[test]
    fn fixture_other_kinds_and_hide() {
        let s = adapt(FIX).unwrap();
        assert!(s.symbols.iter().all(|x| x.name != "Hidden"));
        assert_eq!(get(&s, "package:fx/fx.dart#Shown").kind, Kind::Class);
        let sealed = get(&s, "package:fx/fx.dart#S");
        assert!(
            sealed.modifiers.contains(&"sealed".to_string())
                && sealed.modifiers.contains(&"abstract".to_string())
        );
        assert_eq!(get(&s, "package:fx/fx.dart#M").supertypes[0].relation, "on");
        assert_eq!(
            get(&s, "package:fx/fx.dart#E").supertypes[0].ty.text,
            "String"
        );
        let et = get(&s, "package:fx/fx.dart#ET");
        assert_eq!(et.ext["representation"], json!("int"));
        assert_eq!(et.ext["dartKind"], json!("extension_type"));
        assert_eq!(get(&s, "package:fx/fx.dart#ET.v").kind, Kind::Property);
        let en = get(&s, "package:fx/fx.dart#En");
        assert_eq!(en.kind, Kind::Enum);
        let a = get(&s, "package:fx/fx.dart#En.a");
        assert_eq!((a.kind, a.value.as_deref()), (Kind::EnumCase, Some("En()")));
        assert_eq!(
            s.symbols
                .iter()
                .filter(|x| x.name == "a" && x.parent.as_deref() == Some(&en.id))
                .count(),
            1
        );
        assert_eq!(get(&s, "package:fx/fx.dart#En.values").kind, Kind::Property);
        let f = get(&s, "package:fx/fx.dart#F");
        assert_eq!(f.kind, Kind::TypeAlias);
        assert_eq!(f.ty.as_ref().unwrap().text, "void Function(T, {int n})");
        assert_eq!(
            get(&s, "package:fx/fx.dart#cst").ext["topLevelVariable"],
            json!(true)
        );
        assert_eq!(
            get(&s, "package:fx/fx.dart").ext["exports"][0]["hide"][0],
            json!("Hidden")
        );
    }

    #[test]
    fn protected_and_private() {
        let j = r#"{"package":"p","entry":"lib/p.dart","classes":[{"name":"C","exportedAs":"C",
          "methods":[{"name":"a","annotations":["protected"],"returnType":"void","parameters":[]},
          {"name":"_b","returnType":"void","parameters":[]},
          {"name":"c","annotations":["visibleForTesting"],"returnType":"void","parameters":[{"name":"x","kind":"weird"}]}]}]}"#;
        let s = adapt(j).unwrap();
        assert_eq!(
            get(&s, "package:p/p.dart#C.a").visibility,
            Visibility::Protected
        );
        assert_eq!(
            get(&s, "package:p/p.dart#C._b").visibility,
            Visibility::Private
        );
        assert!(get(&s, "package:p/p.dart#C.c").internal);
        assert_eq!(s.unresolved.len(), 1);
    }

    const LEAK: &str = include_str!("../../../languages/dart/fixtures/samples/leakdemo.json");
    const LIB: &str = "package:demo_lib/demo_lib.dart";

    fn ret_of<'a>(s: &'a Snapshot, id: &str) -> &'a TypeRef {
        get(s, id)
            .signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
    }

    #[test]
    fn json_fields_without_a_slot_are_kept_in_ext() {
        let s = adapt(include_str!(
            "../../../languages/dart/fixtures/samples/testcontainers_core.api.json"
        ))
        .unwrap();
        let d = s
            .symbols
            .iter()
            .find(|x| x.ext.contains_key("doc"))
            .unwrap();
        assert!(d.ext["doc"].as_str().unwrap().starts_with("///"));
        let p = s
            .symbols
            .iter()
            .find(|x| x.ext.contains_key("parameters"))
            .unwrap();
        assert!(p.ext["parameters"][0].get("kind").is_some());
        let leak = adapt(include_str!(
            "../../../languages/dart/fixtures/samples/leakdemo.json"
        ))
        .unwrap();
        assert!(leak.symbols[0].ext["referencedTypes"].is_object());
    }

    #[test]
    fn leak_demo_private_class_is_private() {
        let s = adapt(LEAK).unwrap();
        let p = get(&s, &format!("{LIB}#_Internals"));
        assert_eq!(p.kind, Kind::Class);
        assert_eq!(p.visibility, Visibility::Private);
    }

    #[test]
    fn leak_demo_unexported_class_is_internal() {
        let s = adapt(LEAK).unwrap();
        let h = get(&s, "package:demo_lib/src/hidden.dart#Hidden");
        assert_eq!(h.visibility, Visibility::Internal);
        assert_eq!(h.ext["exported"], json!(false));
        assert!(s.symbols.iter().all(|x| x.id != format!("{LIB}#Hidden")));
    }

    #[test]
    fn leak_demo_peek_and_hidden_return_non_public_classes() {
        let s = adapt(LEAK).unwrap();
        let peek = ret_of(&s, &format!("{LIB}#Client.peek"));
        assert_eq!(peek.text, "_Internals");
        assert_eq!(peek.origin, Origin::Internal);
        assert_eq!(
            peek.target.as_deref(),
            Some(format!("{LIB}#_Internals").as_str())
        );
        let hidden = ret_of(&s, &format!("{LIB}#Client.hidden"));
        assert_eq!(hidden.origin, Origin::Internal);
        assert_eq!(
            hidden.target.as_deref(),
            Some("package:demo_lib/src/hidden.dart#Hidden")
        );
    }

    #[test]
    fn leak_demo_dependency_type_is_external_with_its_library() {
        let s = adapt(LEAK).unwrap();
        let ret = ret_of(&s, &format!("{LIB}#Client.headers"));
        assert_eq!(ret.text, "Headers");
        assert_eq!(ret.origin, Origin::External);
        assert_eq!(ret.target.as_deref(), Some("package:dep/dep.dart#Headers"));
        assert!(s.symbols.iter().all(|x| x.name != "Headers"));
    }

    #[test]
    fn leak_demo_transport_interface_is_exposed() {
        let s = adapt(LEAK).unwrap();
        assert_eq!(get(&s, &format!("{LIB}#Transport")).kind, Kind::Interface);
        let ctor = get(&s, &format!("{LIB}#Client.new"));
        let p = &ctor.signature.as_ref().unwrap().params[0];
        assert_eq!(
            p.ty.as_ref().unwrap().target.as_deref(),
            Some(format!("{LIB}#Transport").as_str())
        );
    }

    #[test]
    fn leak_demo_builtins_come_from_dart_core() {
        let s = adapt(LEAK).unwrap();
        let fetch = ret_of(&s, &format!("{LIB}#Client.fetch"));
        assert_eq!(fetch.origin, Origin::Internal);
        let send = get(&s, &format!("{LIB}#Transport.send"));
        assert_eq!(
            send.signature
                .as_ref()
                .unwrap()
                .returns
                .as_ref()
                .unwrap()
                .origin,
            Origin::Builtin
        );
    }

    const H_INDEX: &str =
        include_str!("../../../languages/dart/fixtures/samples/leakdemo-html/demo_lib/index.html");
    const H_CLIENT: &str = include_str!(
        "../../../languages/dart/fixtures/samples/leakdemo-html/demo_lib/Client-class.html"
    );
    const H_RESPONSE: &str = include_str!(
        "../../../languages/dart/fixtures/samples/leakdemo-html/demo_lib/Response-class.html"
    );
    const H_TRANSPORT: &str = include_str!(
        "../../../languages/dart/fixtures/samples/leakdemo-html/demo_lib/Transport-class.html"
    );

    fn html_snap() -> Snapshot {
        adapt_html(&[H_INDEX, H_CLIENT, H_RESPONSE, H_TRANSPORT]).unwrap()
    }

    #[test]
    fn html_leaks_survive() {
        let s = html_snap();
        assert_eq!(s.package, "demo_lib");
        assert!(s.source.tool.starts_with("dartdoc-html"));
        let p = get(&s, &format!("{LIB}#_Internals"));
        assert_eq!((p.kind, p.visibility), (Kind::Class, Visibility::Private));
        assert_eq!(p.ext["exported"], json!(false));
        let peek = ret_of(&s, &format!("{LIB}#Client.peek"));
        assert_eq!(peek.text, "_Internals");
        assert_eq!(peek.origin, Origin::Internal);
        assert_eq!(
            peek.target.as_deref(),
            Some(format!("{LIB}#_Internals").as_str())
        );
        let hidden = ret_of(&s, &format!("{LIB}#Client.hidden"));
        assert_eq!(
            (hidden.text.as_str(), hidden.origin),
            ("Hidden", Origin::Unknown)
        );
        let headers = ret_of(&s, &format!("{LIB}#Client.headers"));
        assert_eq!(
            (headers.text.as_str(), headers.origin),
            ("Headers", Origin::Unknown)
        );
        assert!(s.unresolved.iter().any(|u| u.reason.contains("`Hidden`")));
        assert_eq!(get(&s, &format!("{LIB}#Transport")).kind, Kind::Interface);
        let fetch = ret_of(&s, &format!("{LIB}#Client.fetch"));
        assert_eq!(
            fetch.target.as_deref(),
            Some(format!("{LIB}#Response").as_str())
        );
        let send = ret_of(&s, &format!("{LIB}#Transport.send"));
        assert_eq!(
            (send.text.as_str(), send.origin),
            ("Future<Response>", Origin::Builtin)
        );
        assert_eq!(send.args[0].origin, Origin::Internal);
    }

    #[test]
    fn html_matches_the_json_dump_for_what_it_shows() {
        let (h, j) = (html_snap(), adapt(LEAK).unwrap());
        for sym in &h.symbols {
            let other = get(&j, &sym.id);
            assert_eq!(sym.kind, other.kind, "{}", sym.id);
            assert_eq!(sym.visibility, other.visibility, "{}", sym.id);
            if sym.ext.get("exported") != Some(&json!(false)) {
                assert_eq!(sym.docs, other.docs, "{}", sym.id);
            }
            let (a, b) = (sym.signature.as_ref(), other.signature.as_ref());
            assert_eq!(
                a.map(|x| x
                    .params
                    .iter()
                    .map(|p| (&p.name, &p.kind))
                    .collect::<Vec<_>>()),
                b.map(|x| x
                    .params
                    .iter()
                    .map(|p| (&p.name, &p.kind))
                    .collect::<Vec<_>>()),
                "{}",
                sym.id
            );
        }
    }

    const MEMBERS_PAGE: &str = r#"<html><head>
<meta name="description" content="API docs for the Box class from the lib library, for the Dart programming language.">
<title>Box class - lib library - Dart API</title></head><body><main>
<div id="dartdoc-main-content" data-below-sidebar="lib&#47;Box-class-sidebar.html">
<h1><span class="kind-class">Box</span> class <span class="signature">&lt;<span class="type-parameter">T extends <a href="../lib/Item-class.html">Item</a></span>&gt;</span>
 <a class="feature feature-sealed">sealed</a></h1>
<section class="desc markdown"><p>A box.</p></section>
<section class="summary" id="constructors"><dl>
<dt id="Box.named" class="callable"><span class="name"><a href="x">named</a></span><span class="signature">(<span class="parameter"><span class="type-annotation">int</span> <span class="parameter-name">a</span></span>, [<span class="parameter"><span class="type-annotation">int</span> <span class="parameter-name">b</span><span class="default-value"> = 2</span></span>])</span></dt><dd><div class="features"><span class="feature">factory</span></div></dd>
</dl></section>
<section class="summary" id="instance-properties"><dl>
<dt id="size" class="property"><span class="name"><a href="x">size</a></span><span class="signature">&#8594; <a href="https://api.dart.dev/stable/3.0.0/dart-core/int-class.html">int</a></span></dt><dd>How big.<div class="features"><span class="feature">final</span></div></dd>
<dt id="label" class="property"><span class="name"><a href="x">label</a></span><span class="signature">&#8594; String?</span></dt><dd><div class="features"><span class="feature">no setter</span></div></dd>
<dt id="hashCode" class="property inherited"><span class="name"><a href="x">hashCode</a></span><span class="signature">&#8594; int</span></dt><dd class="inherited"></dd>
</dl></section>
<section class="summary" id="instance-methods"><dl>
<dt id="send" class="callable deprecated"><span class="name deprecated"><a href="x">send</a></span><span class="signature">(<span class="parameter"><span class="type-annotation"><a href="https://pub.dev/documentation/http/1.2.0/http/Headers-class.html">Headers</a></span> <span class="parameter-name">h</span></span>, {<span class="parameter">required <span class="type-annotation">T</span> <span class="parameter-name">item</span></span>, <span class="parameter"><span class="type-annotation">bool</span> <span class="parameter-name">loud</span><span class="default-value"> = false</span></span>})
<span class="returntype parameter">&#8594; void</span></span></dt><dd>Sends.</dd>
</dl></section>
<section class="summary" id="static-methods"><dl>
<dt id="make" class="callable"><span class="name"><a href="x">make</a></span><span class="signature">()<span class="returntype parameter">&#8594; Box</span></span></dt><dd></dd>
</dl></section>
</div></main><span class="package-name">lib</span></body></html>"#;

    const MEMBERS_LIB: &str = r#"<html><head><title>lib library - Dart API</title></head><body><main>
<div id="dartdoc-main-content" data-below-sidebar="lib&#47;lib-library-sidebar.html"><h1><span class="kind-library">lib</span> library</h1>
<section class="summary" id="functions"><dl>
<dt id="run" class="callable"><span class="name"><a href="x">run</a></span><span class="signature">(<span class="parameter"><span class="type-annotation">int</span> <span class="parameter-name">n</span></span>)<span class="returntype parameter">&#8594; Future&lt;void&gt;</span></span></dt><dd>Runs.</dd>
</dl></section>
<section class="summary" id="constants"><dl>
<dt id="max" class="constant"><span class="name"><a href="x">max</a></span><span class="signature">&#8594; const int = 9</span></dt><dd></dd>
</dl></section>
</div></main><ol><li class="self-crumb">lib.dart</li></ol><span class="package-name">lib</span></body></html>"#;

    #[test]
    fn html_members_parameters_and_origins() {
        let s = adapt_html(&[MEMBERS_LIB, MEMBERS_PAGE]).unwrap();
        let id = "package:lib/lib.dart";
        let b = get(&s, &format!("{id}#Box"));
        assert_eq!(b.modifiers, ["sealed"]);
        assert_eq!(b.type_params[0].name, "T");
        assert_eq!(b.type_params[0].bounds[0].text, "Item");
        let ctor = get(&s, &format!("{id}#Box.named"));
        assert!(ctor.modifiers.contains(&"factory".to_string()));
        let ps = &ctor.signature.as_ref().unwrap().params;
        assert_eq!(ps[0].kind, ParamKind::Positional);
        assert!(!ps[0].optional);
        assert!(ps[1].optional && ps[1].default.as_deref() == Some("2"));
        let send = get(&s, &format!("{id}#Box.send"));
        assert_eq!(
            send.deprecated,
            Some(Deprecation {
                message: None,
                since: None,
                for_removal: false
            })
        );
        let ps = &send.signature.as_ref().unwrap().params;
        let h = ps[0].ty.as_ref().unwrap();
        assert_eq!(
            (h.origin, h.target.as_deref()),
            (Origin::External, Some("package:http/http.dart#Headers"))
        );
        assert_eq!(
            (ps[1].name.as_str(), ps[1].kind, ps[1].optional),
            ("item", ParamKind::KeywordOnly, false)
        );
        assert_eq!(ps[1].ty.as_ref().unwrap().origin, Origin::TypeParam);
        assert_eq!(
            (
                ps[2].name.as_str(),
                ps[2].optional,
                ps[2].default.as_deref()
            ),
            ("loud", true, Some("false"))
        );
        assert!(
            get(&s, &format!("{id}#Box.make"))
                .modifiers
                .contains(&"static".to_string())
        );
        assert_eq!(get(&s, &format!("{id}#Box.size")).kind, Kind::Field);
        assert!(
            get(&s, &format!("{id}#Box.size"))
                .modifiers
                .contains(&"final".to_string())
        );
        let label = get(&s, &format!("{id}#Box.label"));
        assert_eq!(label.kind, Kind::Property);
        assert_eq!(label.ty.as_ref().unwrap().nullable, Some(true));
        assert!(s.symbols.iter().all(|x| x.name != "hashCode"));
        let run = get(&s, &format!("{id}#run"));
        assert_eq!(run.kind, Kind::Function);
        assert_eq!(get(&s, &format!("{id}#max")).kind, Kind::Constant);
    }

    #[test]
    fn html_input_errors() {
        assert!(adapt_html(&[]).is_err());
        assert!(adapt_html(&["<html><body>hi</body></html>"]).is_err());
        assert!(adapt_html(&[H_CLIENT]).is_err());
    }

    /// A dartdoc page: `body` is the main content, `desc` the meta description.
    fn page(desc: &str, body: &str) -> String {
        format!(
            r#"<!DOCTYPE html><html><head><meta name="description" content="{desc}"></head><body>
<div class="package-name">demo_lib</div><ol><li class="self-crumb">demo_lib.dart</li></ol>
<div id="dartdoc-main-content" data-below-sidebar="demo_lib/">{body}</div></body></html>"#
        )
    }

    fn library(body: &str) -> String {
        page(
            "API docs for the demo_lib library, for the Dart programming language.",
            &format!(r#"<h1><span class="kind-library">demo_lib</span> library</h1>{body}"#),
        )
    }

    fn snap(pages: &[String]) -> Snapshot {
        let refs: Vec<&str> = pages.iter().map(String::as_str).collect();
        adapt_html(&refs).unwrap()
    }

    const API_DESC: &str =
        "API docs for the Api class from the demo_lib library, for the Dart programming language.";

    #[test]
    fn html_named_and_optional_parameters_and_typedef_names() {
        let lib = library(
            r#"<section class="summary" id="typedefs"><dl>
<dt id="Callback" class="callable"><span class="name"><a href="Callback.html">Callback</a></span><span class="signature"><span class="returntype parameter">= void Function<span class="signature">(<span class="parameter" id="param-message"><span class="type-annotation"><a href="https://api.dart.dev/stable/3.13.0/dart-core/String-class.html">String</a></span> <span class="parameter-name">message</span></span>)</span></span></span></dt>
<dd>Callback type.</dd></dl></section>"#,
        );
        let class = page(
            API_DESC,
            r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><h2>Methods</h2><dl class="callables">
<dt id="find" class="callable"><span class="name"><a href="../demo_lib/Api/find.html">find</a></span><span class="signature">(<wbr><span class="parameter" id="find-param-key"><span class="type-annotation">String</span> <span class="parameter-name">key</span>, {</span><span class="parameter" id="find-param-limit"><span>required</span> <span class="type-annotation"><a href="https://api.dart.dev/stable/3.13.0/dart-core/int-class.html">int</a></span> <span class="parameter-name">limit</span>, </span><span class="parameter" id="find-param-offset"><span class="type-annotation"><a href="https://api.dart.dev/stable/3.13.0/dart-core/int-class.html">int</a></span> <span class="parameter-name">offset</span> = <span class="default-value">0</span></span>}) <span class="returntype parameter">&#8594; String?</span></span></dt>
<dd>Find one.</dd>
<dt id="pick" class="callable"><span class="name"><a href="../demo_lib/Api/pick.html">pick</a></span><span class="signature">([<span class="parameter" id="pick-param-x"><span class="type-annotation">int</span> <span class="parameter-name">x</span></span>]) <span class="returntype parameter">&#8594; void</span></span></dt>
<dd>Pick.</dd>
</dl></section>"#,
        );
        let s = snap(&[lib, class]);
        let find = get(&s, "package:demo_lib/demo_lib.dart#Api.find");
        let params = &find.signature.as_ref().unwrap().params;
        let shape: Vec<_> = params
            .iter()
            .map(|p| (p.name.as_str(), p.kind, p.optional, p.default.as_deref()))
            .collect();
        assert_eq!(
            shape,
            vec![
                ("key", ParamKind::Positional, false, None),
                ("limit", ParamKind::KeywordOnly, false, None),
                ("offset", ParamKind::KeywordOnly, true, Some("0")),
            ]
        );
        let pick = get(&s, "package:demo_lib/demo_lib.dart#Api.pick");
        let p = &pick.signature.as_ref().unwrap().params[0];
        assert_eq!((p.kind, p.optional), (ParamKind::Positional, true));
        // The parameter name of a function type is not a type that could leak.
        assert!(s.unresolved.iter().all(|u| !u.reason.contains("`message`")));
    }

    #[test]
    fn html_constructor_modifier_deprecation_and_property_kinds() {
        let class = page(
            API_DESC,
            r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="constructors"><dl class="constructor-summary-list">
<dt id="Api.empty" class="callable"><span class="name"><a href="../demo_lib/Api/Api.empty.html">Api.empty</a></span><span class="signature">()</span></dt>
<dd>Empty.<div class="constructor-modifier features">factory</div></dd></dl></section>
<section class="summary offset-anchor" id="instance-methods"><h2>Methods</h2><dl class="callables">
<dt id="old" class="callable"><span class="name deprecated"><a class="deprecated" href="../demo_lib/Api/old.html">old</a></span><span class="signature">() <span class="returntype parameter">&#8594; void</span></span></dt>
<dd>Old.</dd></dl></section>
<section class="summary offset-anchor" id="instance-properties"><h2>Properties</h2><dl class="properties">
<dt id="count" class="property"><span class="name"><a href="../demo_lib/Api/count.html">count</a></span> <span class="signature">&#8594; int</span></dt>
<dd>Read only.</dd>
<dt id="value" class="property"><span class="name"><a href="../demo_lib/Api/value.html">value</a></span> <span class="signature">&#8596; int</span></dt>
<dd>Read write.<div class="features"><span class="feature">getter/setter pair</span></div></dd>
<dt id="store" class="property"><span class="name"><a href="../demo_lib/Api/store.html">store</a></span> <span class="signature">&#8594; String</span></dt>
<dd>Final.<div class="features"><span class="feature">final</span></div></dd></dl></section>"#,
        );
        let s = snap(&[library(""), class]);
        let id = "package:demo_lib/demo_lib.dart#Api";
        let empty = get(&s, &format!("{id}.empty"));
        assert_eq!(empty.kind, Kind::Constructor);
        assert_eq!(empty.ext["ctorKind"], json!("factory"));
        assert!(get(&s, &format!("{id}.old")).deprecated.is_some());
        assert_eq!(get(&s, &format!("{id}.count")).kind, Kind::Property);
        let value = get(&s, &format!("{id}.value"));
        assert_eq!(value.kind, Kind::Field);
        assert_eq!(value.ty.as_ref().unwrap().text, "int");
        assert_eq!(get(&s, &format!("{id}.store")).kind, Kind::Field);
    }

    #[test]
    fn html_single_library_keeps_declarations_named_by_another_directive() {
        let class = page(
            "API docs for the Api class from the renamed_lib library, for the Dart programming language.",
            r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><dl class="callables">
<dt id="run" class="callable"><span class="name"><a href="../demo_lib/Api/run.html">run</a></span><span class="signature">() <span class="returntype parameter">&#8594; void</span></span></dt>
<dd>Run.</dd></dl></section>"#,
        );
        let s = snap(&[library(""), class]);
        assert!(
            s.symbols
                .iter()
                .any(|x| x.id == "package:demo_lib/demo_lib.dart#Api.run")
        );
    }

    #[test]
    fn html_abstract_members_carry_the_abstract_modifier() {
        let class = page(
            API_DESC,
            r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><dl class="callables">
<dt id="run" class="callable"><span class="name"><a href="../demo_lib/Api/run.html">run</a></span><span class="signature">() <span class="returntype parameter">&#8594; void</span></span></dt>
<dd>Run.<div class="features"><span class="feature">abstract</span></div></dd>
<dt id="stop" class="callable"><span class="name"><a href="../demo_lib/Api/stop.html">stop</a></span><span class="signature">() <span class="returntype parameter">&#8594; void</span></span></dt>
<dd>Stop.</dd></dl></section>"#,
        );
        let s = snap(&[library(""), class]);
        let id = "package:demo_lib/demo_lib.dart#Api";
        assert!(
            get(&s, &format!("{id}.run"))
                .modifiers
                .contains(&"abstract".to_string())
        );
        assert!(
            !get(&s, &format!("{id}.stop"))
                .modifiers
                .contains(&"abstract".to_string())
        );
    }

    #[test]
    fn html_inherited_and_extension_members_are_not_declared_here() {
        let class = page(
            API_DESC,
            r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><h2>Methods</h2><dl class="callables">
<dt id="toString" class="callable inherited"><span class="name">toString</span><span class="signature">() <span class="returntype parameter">&#8594; String</span></span></dt>
<dd class="inherited">Inherited.</dd>
<dt id="name" class="property"><span class="name">name</span><span class="signature">&#8594; String</span></dt>
<dd><p class="from-extension"><span>Available on Enum, provided by the EnumName extension</span></p>The name.</dd>
<dt id="shout" class="callable"><span class="name">shout</span><span class="signature">() <span class="returntype parameter">&#8594; String</span></span></dt>
<dd>Shouts.<div class="features"><span class="feature">inherited</span></div></dd></dl></section>"#,
        );
        let s = snap(&[library(""), class]);
        assert!(s.symbols.iter().all(|x| !x.id.ends_with("#Api.toString")));
        assert!(s.symbols.iter().all(|x| !x.id.ends_with("#Api.name")));
        let shout = get(&s, "package:demo_lib/demo_lib.dart#Api.shout");
        assert_eq!(shout.docs.as_deref(), Some("Shouts."));
    }

    #[test]
    fn html_enum_values_generic_names_and_kinds_from_the_heading() {
        let lib = library(
            r#"<section class="summary offset-anchor" id="extensions"><dl>
<dt id="StringExt" class=""><span class="name">StringExt</span></dt><dd>Ext.</dd></dl></section>"#,
        );
        let level = page(
            "API docs for the Level enum from the demo_lib library, for the Dart programming language.",
            r#"<h1><span class="kind-enum">Level</span> enum</h1>
<section class="desc markdown"><p>Levels.</p></section>
<section class="summary offset-anchor" id="values"><h2>Values</h2><dl class="properties">
<dt id="low" class="constant"><span class="name">low</span> <span class="signature">&#8594; const <a href="../demo_lib/Level.html">Level</a></span></dt>
<dd><p>Low.</p><div><span class="signature"><code>const Level(1)</code></span></div></dd></dl></section>"#,
        );
        let repo = page(
            "API docs for the Repo class from the demo_lib library, for the Dart programming language.",
            r#"<h1><span class="kind-class">Repo&lt;<wbr><span class="type-parameter">T extends Comparable&lt;<wbr><span class="type-parameter">T</span>&gt;</span>, <span class="type-parameter">K</span>&gt;</span> class</h1>"#,
        );
        let ext = page(
            "API docs for the StringExt extension from the demo_lib library, for the Dart programming language.",
            r#"<h1><span class="kind-class">StringExt</span> extension</h1>"#,
        );
        let ext_type = page(
            "API docs for the UserId extension type from the demo_lib library, for the Dart programming language.",
            r#"<h1><span class="kind-class">UserId</span> extension type</h1>"#,
        );
        let s = snap(&[lib, level, repo, ext, ext_type]);
        let low = get(&s, "package:demo_lib/demo_lib.dart#Level.low");
        assert_eq!(low.kind, Kind::EnumCase);
        // The constant's summary docs are carried on the enum case.
        assert_eq!(low.docs.as_deref(), Some("Low."));
        let repo = get(&s, "package:demo_lib/demo_lib.dart#Repo");
        assert_eq!(repo.kind, Kind::Class);
        let names: Vec<_> = repo.type_params.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["T", "K"]);
        assert_eq!(repo.type_params[0].bounds[0].text, "Comparable<T>");
        assert_eq!(
            get(&s, "package:demo_lib/demo_lib.dart#StringExt").kind,
            Kind::Extension
        );
        let user = get(&s, "package:demo_lib/demo_lib.dart#UserId");
        assert_eq!(user.kind, Kind::Other);
        assert_eq!(user.ext["dartKind"], json!("extension_type"));
    }

    #[test]
    fn html_bare_links_to_this_library_resolve_to_its_declarations() {
        let class = page(
            API_DESC,
            r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><h2>Methods</h2><dl class="callables">
<dt id="level" class="callable"><span class="name">level</span><span class="signature">() <span class="returntype parameter">&#8594; <a href="../demo_lib/Level.html">Level</a></span></span></dt>
<dd>Level.</dd></dl></section>"#,
        );
        let level = page(
            "API docs for the Level enum from the demo_lib library, for the Dart programming language.",
            r#"<h1><span class="kind-enum">Level</span> enum</h1>"#,
        );
        let s = snap(&[library(""), class, level]);
        let ret = ret_of(&s, "package:demo_lib/demo_lib.dart#Api.level");
        assert_eq!(ret.origin, Origin::Internal);
        assert_eq!(
            ret.target.as_deref(),
            Some("package:demo_lib/demo_lib.dart#Level")
        );
    }

    #[test]
    fn html_member_pages_give_annotations_factory_and_visibility() {
        let lib = library(
            r#"<section class="summary offset-anchor" id="functions"><h2>Functions</h2><dl class="callables">
<dt id="helper" class="callable"><span class="name"><a href="../demo_lib/helper.html">helper</a></span><span class="signature">() <span class="returntype parameter">&#8594; String</span></span></dt>
<dd>Helper.</dd></dl></section>"#,
        );
        let class = page(
            API_DESC,
            r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="constructors"><dl class="constructor-summary-list">
<dt id="Api.empty" class="callable"><span class="name"><a href="../demo_lib/Api/Api.empty.html">Api.empty</a></span><span class="signature">()</span></dt><dd>Empty.</dd></dl></section>
<section class="summary offset-anchor" id="instance-methods"><h2>Methods</h2><dl class="callables">
<dt id="p" class="callable"><span class="name"><a href="../demo_lib/Api/p.html">p</a></span><span class="signature">() <span class="returntype parameter">&#8594; void</span></span></dt>
<dd>P.</dd></dl></section>"#,
        );
        let helper = page(
            "API docs for the helper function from the demo_lib library, for the Dart programming language.",
            r#"<h1><span class="kind-function">helper</span> function</h1>
<section class="summary source-code" id="source"><pre class="language-dart"><code class="language-dart">@visibleForTesting String helper() =&gt; 'x';</code></pre></section>"#,
        );
        let p = page(
            "API docs for the p method from the Api class, for the Dart programming language.",
            r#"<h1><span class="kind-method">p</span> method</h1>
<section class="summary source-code" id="source"><pre class="language-dart"><code class="language-dart">@protected void p() {}</code></pre></section>"#,
        );
        let empty = page(
            "API docs for the Api.empty constructor from Class Api from the demo_lib library, for the Dart programming language.",
            r#"<h1><span class="kind-constructor">Api.empty</span> constructor</h1>
<section class="summary source-code" id="source"><pre class="language-dart"><code class="language-dart">factory Api.empty() =&gt; Api();</code></pre></section>"#,
        );
        let s = snap(&[lib, class, helper, p, empty]);
        let id = "package:demo_lib/demo_lib.dart";
        let h = get(&s, &format!("{id}#helper"));
        assert!(h.internal);
        assert_eq!(h.annotations, ["visibleForTesting"]);
        assert_eq!(
            get(&s, &format!("{id}#Api.p")).visibility,
            Visibility::Protected
        );
        assert_eq!(
            get(&s, &format!("{id}#Api.empty")).ext["ctorKind"],
            json!("factory")
        );
    }

    #[test]
    fn html_property_kinds_follow_the_member_page() {
        let api = page(
            API_DESC,
            r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-properties"><dl class="properties">
<dt id="count" class="property"><span class="name"><a href="../demo_lib/Api/count.html">count</a></span> <span class="signature">&#8594; int</span></dt><dd>Count.<div class="features"><span class="feature">no setter</span></div></dd>
<dt id="name" class="property"><span class="name"><a href="../demo_lib/Api/name.html">name</a></span> <span class="signature">&#8596; String</span></dt><dd>Name.<div class="features"><span class="feature">getter/setter pair</span></div></dd>
<dt id="level" class="property"><span class="name"><a href="../demo_lib/Api/level.html">level</a></span> <span class="signature">&#8596; int</span></dt><dd>Level.<div class="features"><span class="feature">getter/setter pair</span></div></dd>
<dt id="sink" class="property"><span class="name"><a href="../demo_lib/Api/sink.html">sink</a></span> <span class="signature">&#8592; void Function(int)</span></dt><dd>Sink.<div class="features"><span class="feature">no getter</span></div></dd>
<dt id="limit" class="property"><span class="name"><a href="../demo_lib/Api/limit.html">limit</a></span> <span class="signature">&#8594; int</span></dt><dd>Limit.<div class="features"><span class="feature">final</span></div></dd>
<dt id="ceiling" class="property"><span class="name"><a href="../demo_lib/Api/ceiling.html">ceiling</a></span> <span class="signature">&#8594; int</span></dt><dd>Ceiling.</dd>
</dl></section>"#,
        );
        let member = |name: &str, code: &str| {
            page(
                &format!(
                    "API docs for the {name} property from Class Api from the demo_lib library, for the Dart programming language."
                ),
                &format!(
                    r#"<h1><span class="kind-property">{name}</span> property</h1>
<section class="summary source-code" id="source"><pre class="language-dart"><code class="language-dart">{code}</code></pre></section>"#
                ),
            )
        };
        let s = snap(&[
            library(""),
            api,
            member("count", "int get count =&gt; 1;"),
            member("name", "String name;"),
            member("level", "int get level =&gt; 0;"),
            member("sink", "set sink(void Function(int) handler);"),
            member("limit", "final int limit;"),
            member("ceiling", "static const int ceiling = 3;"),
        ]);
        let id = "package:demo_lib/demo_lib.dart#Api";
        assert_eq!(get(&s, &format!("{id}.count")).kind, Kind::Property);
        assert!(
            get(&s, &format!("{id}.count"))
                .modifiers
                .contains(&"get".to_string())
        );
        assert_eq!(get(&s, &format!("{id}.name")).kind, Kind::Field);
        // A getter with a setter: the getter, and a setter of the getter's type.
        assert!(
            get(&s, &format!("{id}.level"))
                .modifiers
                .contains(&"get".to_string())
        );
        let set = get(&s, &format!("{id}.level="));
        assert!(set.modifiers.contains(&"set".to_string()));
        assert_eq!(set.ty.as_ref().unwrap().text, "int");
        // A setter-only property is a setter whose parameter name is in the declaration.
        let sink = get(&s, &format!("{id}.sink="));
        assert!(sink.modifiers.contains(&"set".to_string()));
        let p = &sink.signature.as_ref().unwrap().params[0];
        assert_eq!(
            (p.name.as_str(), p.kind),
            ("handler", ParamKind::Positional)
        );
        assert_eq!(get(&s, &format!("{id}.limit")).kind, Kind::Field);
        assert!(
            get(&s, &format!("{id}.limit"))
                .modifiers
                .contains(&"final".to_string())
        );
        // A `const` shows an arrow but has no getter in its declaration, so it is a field.
        assert_eq!(get(&s, &format!("{id}.ceiling")).kind, Kind::Field);
    }

    #[test]
    fn malformed_input_errors() {
        assert!(adapt("not json").is_err());
        assert!(adapt("[1]").is_err());
        assert!(adapt(r#"{"entry":"lib/x.dart"}"#).is_err());
    }
}
