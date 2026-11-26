//! Adapter for the `dotnet-api-dump/1` JSON produced by `extractors/dotnet` (a reflection
//! emitter over a compiled assembly).
//!
//! Decisions:
//! - Ids are built from CLR names only: types use `FullName` (generic arity as `` `N``, nested
//!   types dot-joined); members use `Type#Name(paramTypes)` with `Type#.ctor(...)` for
//!   constructors, `ref `/`out `/`in ` prefixed on by-reference parameters, ``Name``N`` for
//!   generic methods and `->Return` appended for `op_Implicit`/`op_Explicit`.
//! - Visibility is the effective one: a member is never more visible than its containing type
//!   (nested types in non-public types are flattened down), and a `protected` member of a
//!   sealed or static type is reported `internal` since nobody can reach it. The raw
//!   accessibility is kept in `ext.accessibility` when it was not plain `public`.
//!   `protected internal` maps to `protected`; `private protected` to `private`.
//! - Tool noise is dropped: compiler-synthesised members (names containing `<` or `$`, e.g.
//!   record `<Clone>$`), `System.Object`/`System.ValueType`/`System.Enum` base types, and the
//!   blanket interface list of enums (`IComparable`, `IConvertible`, ...).
//! - The interface list is already flattened (inherited ones included) and cannot be split
//!   into direct and inherited; this is flagged in `ext.interfaces_flattened`.
//! - `async` and `isExtension` are implementation details of the signature, so they live in
//!   `ext` rather than `modifiers`. `in` parameters are `ByRef` with the name recorded in
//!   `ext.in_params`.
//! - Types are parsed into `TypeRef.args` (generics, arrays as one element arg, `T?` keeps the
//!   text and takes origin/target from the inner type). Origin is `Internal` for types in the
//!   dump or under the assembly's name (`target` only when the dump has them, since the dump
//!   may be a subset), `Builtin` for `System.*`/`Microsoft.*`, `External` for other dotted
//!   names, `TypeParam` for a generic parameter in scope (also inside `args`), `Unknown` only
//!   when a bare name cannot be attributed to any of these.
//! - Nullability is only top-level in the input; nested nullability cannot be recovered.
//! - Assembly version, target framework and references have no slot and are recorded as an
//!   informational `unresolved` entry.

use crate::model::*;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize, Default)]
#[serde(default)]
struct Dump {
    schema: String,
    assembly: String,
    version: Option<String>,
    #[serde(rename = "targetFramework")]
    target_framework: Option<String>,
    references: Vec<String>,
    types: Vec<RawType>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawType {
    kind: String,
    name: String,
    #[serde(rename = "fullName")]
    full_name: String,
    namespace: Option<String>,
    #[serde(rename = "declaringType")]
    declaring_type: Option<String>,
    visibility: String,
    modifiers: Vec<String>,
    #[serde(rename = "isReadonlyStruct")]
    is_readonly_struct: bool,
    generics: Vec<RawGeneric>,
    #[serde(rename = "baseType")]
    base_type: Option<String>,
    interfaces: Vec<String>,
    attributes: Vec<RawAttr>,
    obsolete: Option<String>,
    doc: Option<String>,
    #[serde(rename = "underlyingType")]
    underlying_type: Option<String>,
    #[serde(rename = "isFlags")]
    is_flags: bool,
    members: Vec<RawMember>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawGeneric {
    name: String,
    variance: String,
    constraints: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawAttr {
    #[serde(rename = "type")]
    ty: String,
    args: Vec<String>,
    named: BTreeMap<String, String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawParam {
    name: String,
    position: Option<i64>,
    #[serde(rename = "type")]
    ty: String,
    modifier: String,
    nullable: Option<String>,
    #[serde(rename = "hasDefault")]
    has_default: bool,
    default: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawMember {
    id: Option<String>,
    kind: String,
    name: String,
    visibility: String,
    modifiers: Vec<String>,
    generics: Vec<RawGeneric>,
    parameters: Vec<RawParam>,
    #[serde(rename = "returnType")]
    return_type: Option<String>,
    #[serde(rename = "returnNullable")]
    return_nullable: Option<String>,
    #[serde(rename = "isExtension")]
    is_extension: bool,
    #[serde(rename = "isAsync")]
    is_async: bool,
    #[serde(rename = "type")]
    ty: Option<String>,
    nullable: Option<String>,
    getter: Option<String>,
    setter: Option<String>,
    #[serde(rename = "setterIsInit")]
    setter_is_init: bool,
    #[serde(rename = "constantValue")]
    constant_value: Option<String>,
    attributes: Vec<RawAttr>,
    obsolete: Option<String>,
    doc: Option<String>,
}

fn rank(v: Visibility) -> u8 {
    match v {
        Visibility::Public => 3,
        Visibility::Protected => 2,
        Visibility::Internal => 1,
        _ => 0,
    }
}

fn map_vis(s: &str) -> Option<Visibility> {
    Some(match s {
        "public" => Visibility::Public,
        "protected" | "protected internal" => Visibility::Protected,
        "internal" => Visibility::Internal,
        "private" | "private protected" => Visibility::Private,
        _ => return None,
    })
}

struct Ctx<'a> {
    assembly: &'a str,
    known: BTreeSet<&'a str>,
}

impl Ctx<'_> {
    fn origin(&self, base: &str, scope: &[String]) -> (Origin, Option<String>) {
        if scope.iter().any(|g| g == base) {
            return (Origin::TypeParam, None);
        }
        let in_dump = self.known.contains(base);
        let target = in_dump.then(|| base.to_string());
        let origin = if in_dump || base.starts_with(&format!("{}.", self.assembly)) {
            Origin::Internal
        } else if base.starts_with("System.") || base.starts_with("Microsoft.") {
            Origin::Builtin
        } else if base.contains('.') {
            Origin::External
        } else {
            Origin::Unknown
        };
        (origin, target)
    }

    fn parse(&self, text: &str, scope: &[String]) -> TypeRef {
        let text = text.trim();
        if let Some(inner) = text.strip_suffix('?') {
            let i = self.parse(inner, scope);
            return TypeRef {
                text: text.to_string(),
                nullable: Some(true),
                ..i
            };
        }
        if let Some(inner) = text.strip_suffix('*') {
            let mut t = TypeRef::text(text);
            t.origin = Origin::Builtin;
            t.args = vec![self.parse(inner, scope)];
            return t;
        }
        if text.ends_with(']')
            && let Some(open) = text.rfind('[')
            && text[open + 1..text.len() - 1].chars().all(|c| c == ',')
        {
            let mut t = TypeRef::text(text);
            t.origin = Origin::Builtin;
            t.args = vec![self.parse(&text[..open], scope)];
            return t;
        }
        let mut t = TypeRef::text(text);
        let mut base = text.to_string();
        if text.ends_with('>')
            && let Some(lt) = text.find('<')
        {
            let args = split_top(&text[lt + 1..text.len() - 1]);
            base = format!("{}`{}", &text[..lt], args.len());
            t.args = args.iter().map(|a| self.parse(a, scope)).collect();
        }
        let (o, target) = self.origin(&base, scope);
        t.origin = o;
        t.target = target;
        t
    }
}

fn split_top(s: &str) -> Vec<String> {
    let (mut out, mut depth, mut cur) = (vec![], 0i32, String::new());
    for c in s.chars() {
        match c {
            '<' | '[' => depth += 1,
            '>' | ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn strip_arity(name: &str) -> &str {
    name.split('`').next().unwrap_or(name)
}

fn nullable_of(n: &Option<String>) -> Option<bool> {
    match n.as_deref() {
        Some("annotated") => Some(true),
        Some("notAnnotated") => Some(false),
        _ => None,
    }
}

fn typed(c: &Ctx, text: &str, null: &Option<String>, scope: &[String]) -> TypeRef {
    let mut t = c.parse(text, scope);
    if t.nullable.is_none() {
        t.nullable = nullable_of(null);
    }
    t
}

fn type_params(c: &Ctx, gens: &[RawGeneric], scope: &[String]) -> Vec<TypeParam> {
    gens.iter()
        .map(|g| TypeParam {
            name: g.name.clone(),
            bounds: g
                .constraints
                .iter()
                .map(|b| {
                    let mut t = c.parse(b, scope);
                    if matches!(b.as_str(), "class" | "struct" | "new()") {
                        t.origin = Origin::Builtin;
                    }
                    t
                })
                .collect(),
            variance: (!g.variance.is_empty()).then(|| g.variance.clone()),
            default: None,
        })
        .collect()
}

fn annotation(a: &RawAttr) -> String {
    let mut parts: Vec<String> = a.args.clone();
    parts.extend(a.named.iter().map(|(k, v)| format!("{k}={v}")));
    if parts.is_empty() {
        a.ty.clone()
    } else {
        format!("{}({})", a.ty, parts.join(", "))
    }
}

fn deprecation(obsolete: &Option<String>, attrs: &[RawAttr]) -> Option<Deprecation> {
    let msg = obsolete.as_ref()?;
    let for_removal = attrs
        .iter()
        .find(|a| a.ty.ends_with("ObsoleteAttribute"))
        .map(|a| {
            a.args
                .get(1)
                .is_some_and(|v| v.eq_ignore_ascii_case("true"))
                || a.named
                    .get("error")
                    .is_some_and(|v| v.eq_ignore_ascii_case("true"))
        })
        .unwrap_or(false);
    Some(Deprecation {
        message: (!msg.is_empty()).then(|| msg.clone()),
        since: None,
        for_removal,
    })
}

fn hidden_from_editor(attrs: &[RawAttr]) -> bool {
    attrs.iter().any(|a| {
        a.ty.ends_with("EditorBrowsableAttribute")
            && a.args
                .first()
                .is_some_and(|v| v == "1" || v.ends_with("Never"))
    })
}

fn split_mods(mods: &[String]) -> Vec<String> {
    let mut out: Vec<String> = mods
        .iter()
        .flat_map(|m| m.split(' ').map(String::from))
        .collect();
    out.dedup();
    out
}

fn effective_type_vis(full: &str, by_name: &BTreeMap<&str, &RawType>, depth: usize) -> Visibility {
    let Some(t) = by_name.get(full) else {
        return Visibility::Unknown;
    };
    let own = map_vis(&t.visibility).unwrap_or(Visibility::Unknown);
    match &t.declaring_type {
        Some(p) if depth < 32 && by_name.contains_key(p.as_str()) => {
            let po = effective_type_vis(p, by_name, depth + 1);
            if rank(po) < rank(own) { po } else { own }
        }
        _ => own,
    }
}

fn param_id(p: &RawParam) -> String {
    match p.modifier.as_str() {
        "ref" | "out" | "in" => format!("{} {}", p.modifier, p.ty),
        _ => p.ty.clone(),
    }
}

fn member_id(type_id: &str, m: &RawMember) -> String {
    let name = if m.kind == "constructor" {
        ".ctor".to_string()
    } else {
        m.name.clone()
    };
    let arity = if m.generics.is_empty() {
        String::new()
    } else {
        format!("``{}", m.generics.len())
    };
    let callable = matches!(
        m.kind.as_str(),
        "constructor" | "method" | "operator" | "indexer"
    );
    let params = if callable || !m.parameters.is_empty() {
        format!(
            "({})",
            m.parameters
                .iter()
                .map(param_id)
                .collect::<Vec<_>>()
                .join(",")
        )
    } else {
        String::new()
    };
    let ret = match (m.name.as_str(), &m.return_type) {
        ("op_Implicit" | "op_Explicit", Some(r)) => format!("->{r}"),
        _ => String::new(),
    };
    format!("{type_id}#{name}{arity}{params}{ret}")
}

/// Convert the raw dotnet tool output into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let dump: Dump = serde_json::from_str(input).context("invalid dotnet api dump JSON")?;
    if !dump.schema.starts_with("dotnet-api-dump/") {
        bail!("unsupported dotnet dump schema {:?}", dump.schema);
    }
    let by_name: BTreeMap<&str, &RawType> = dump
        .types
        .iter()
        .map(|t| (t.full_name.as_str(), t))
        .collect();
    let ctx = Ctx {
        assembly: &dump.assembly,
        known: by_name.keys().copied().collect(),
    };
    let mut symbols: Vec<Symbol> = vec![];
    let mut unresolved = vec![];

    let mut info = vec![];
    if let Some(v) = &dump.version {
        info.push(format!("assemblyVersion={v}"));
    }
    if let Some(f) = &dump.target_framework {
        info.push(format!("targetFramework={f}"));
    }
    if !dump.references.is_empty() {
        info.push(format!("references={}", dump.references.join(";")));
    }
    if !info.is_empty() {
        unresolved.push(Unresolved {
            symbol: None,
            reason: format!("no snapshot slot for assembly metadata: {}", info.join(" ")),
        });
    }

    for t in &dump.types {
        let id = t.full_name.clone();
        let kind = match t.kind.as_str() {
            "class" => Kind::Class,
            "struct" => Kind::Struct,
            "interface" => Kind::Interface,
            "enum" => Kind::Enum,
            "delegate" => Kind::Other,
            other => {
                unresolved.push(Unresolved {
                    symbol: Some(id.clone()),
                    reason: format!("unknown type kind {other:?}, mapped to other"),
                });
                Kind::Other
            }
        };
        let raw_vis = map_vis(&t.visibility);
        if raw_vis.is_none() {
            unresolved.push(Unresolved {
                symbol: Some(id.clone()),
                reason: format!("unknown visibility {:?}", t.visibility),
            });
        }
        let tvis = effective_type_vis(&id, &by_name, 0);
        let mut scope: Vec<String> = t.generics.iter().map(|g| g.name.clone()).collect();
        let mut p = t.declaring_type.as_deref();
        while let Some(parent) = p.and_then(|n| by_name.get(n)) {
            scope.extend(parent.generics.iter().map(|g| g.name.clone()));
            p = parent.declaring_type.as_deref();
        }

        let mut s = Symbol::new(id.clone(), kind, strip_arity(&t.name));
        s.parent = t
            .declaring_type
            .clone()
            .filter(|p| by_name.contains_key(p.as_str()));
        s.visibility = tvis;
        s.modifiers = split_mods(&t.modifiers);
        if t.is_readonly_struct {
            s.modifiers.push("readonly".into());
        }
        s.type_params = type_params(&ctx, &t.generics, &scope);
        if let Some(b) = &t.base_type
            && !matches!(
                b.as_str(),
                "System.Object" | "System.ValueType" | "System.Enum"
            )
        {
            s.supertypes.push(Supertype {
                relation: "extends".into(),
                ty: ctx.parse(b, &scope),
            });
        }
        if kind != Kind::Enum {
            let rel = if kind == Kind::Interface {
                "extends"
            } else {
                "implements"
            };
            s.supertypes.extend(t.interfaces.iter().map(|i| Supertype {
                relation: rel.into(),
                ty: ctx.parse(i, &scope),
            }));
            if !t.interfaces.is_empty() {
                s.ext.insert("interfaces_flattened".into(), json!(true));
            }
        }
        s.deprecated = deprecation(&t.obsolete, &t.attributes);
        s.internal = hidden_from_editor(&t.attributes);
        s.docs = t.doc.clone().filter(|d| !d.is_empty());
        s.annotations = t.attributes.iter().map(annotation).collect();
        if let Some(ns) = &t.namespace {
            s.ext.insert("namespace".into(), json!(ns));
        }
        if t.visibility != "public" {
            s.ext.insert("accessibility".into(), json!(t.visibility));
        }
        s.ext.insert("kind".into(), json!(t.kind));
        s.ext.insert("visibility".into(), json!(t.visibility));
        if let Some(b) = &t.base_type {
            s.ext.insert("baseType".into(), json!(b));
        }
        if !t.interfaces.is_empty() {
            s.ext.insert("interfaces".into(), json!(t.interfaces));
        }
        if t.kind == "delegate" {
            s.ext.insert("delegate".into(), json!(true));
        }
        if kind == Kind::Enum {
            if let Some(u) = &t.underlying_type {
                s.ext.insert("underlying_type".into(), json!(u));
            }
            if t.is_flags {
                s.ext.insert("flags".into(), json!(true));
            }
        }
        symbols.push(s);

        let sealed_or_static =
            t.modifiers.iter().any(|m| m == "sealed" || m == "static") || t.kind == "struct";
        for m in &t.members {
            if m.name.contains('<') || m.name.contains('$') {
                continue;
            }
            let mid = member_id(&id, m);
            let kind = match m.kind.as_str() {
                "constructor" => Kind::Constructor,
                "method" | "operator" => Kind::Method,
                "property" | "indexer" => Kind::Property,
                "field" if m.modifiers.iter().any(|x| x == "const") => Kind::Constant,
                "field" => Kind::Field,
                "enumMember" => Kind::EnumCase,
                "event" => Kind::Event,
                other => {
                    unresolved.push(Unresolved {
                        symbol: Some(mid.clone()),
                        reason: format!("unknown member kind {other:?}, mapped to other"),
                    });
                    Kind::Other
                }
            };
            let mut mscope = scope.clone();
            mscope.extend(m.generics.iter().map(|g| g.name.clone()));
            let mut s = Symbol::new(mid.clone(), kind, m.name.clone());
            s.parent = Some(id.clone());
            let mv = map_vis(&m.visibility).unwrap_or_else(|| {
                unresolved.push(Unresolved {
                    symbol: Some(mid.clone()),
                    reason: format!("unknown visibility {:?}", m.visibility),
                });
                Visibility::Unknown
            });
            let mut vis = if rank(tvis) < rank(mv) { tvis } else { mv };
            if vis == Visibility::Protected && sealed_or_static {
                vis = Visibility::Internal;
            }
            s.visibility = vis;
            if m.visibility != "public" {
                s.ext.insert("accessibility".into(), json!(m.visibility));
            }
            s.ext.insert("kind".into(), json!(m.kind));
            s.ext.insert("visibility".into(), json!(m.visibility));
            if let Some(i) = &m.id {
                s.ext.insert("id".into(), json!(i));
            }
            if let Some(n) = &m.return_nullable {
                s.ext.insert("returnNullable".into(), json!(n));
            }
            if let Some(n) = &m.nullable {
                s.ext.insert("nullable".into(), json!(n));
            }
            if let Some(r) = &m.return_type {
                s.ext.insert("returnType".into(), json!(r));
            }
            if !m.parameters.is_empty() {
                let raw: Vec<serde_json::Value> = m
                    .parameters
                    .iter()
                    .map(|p| {
                        json!({
                            "name": p.name,
                            "position": p.position,
                            "modifier": p.modifier,
                            "nullable": p.nullable,
                        })
                    })
                    .collect();
                s.ext.insert("parameters".into(), json!(raw));
            }
            s.modifiers = split_mods(&m.modifiers);
            s.type_params = type_params(&ctx, &m.generics, &mscope);
            let is_callable = matches!(m.kind.as_str(), "constructor" | "method" | "operator");
            if is_callable || m.kind == "indexer" || !m.parameters.is_empty() {
                let mut in_params = vec![];
                let params: Vec<Param> = m
                    .parameters
                    .iter()
                    .map(|p| {
                        if p.modifier == "in" {
                            in_params.push(p.name.clone());
                        }
                        Param {
                            name: p.name.clone(),
                            kind: match p.modifier.as_str() {
                                "ref" | "in" => ParamKind::ByRef,
                                "out" => ParamKind::Out,
                                "params" => ParamKind::Variadic,
                                _ => ParamKind::Positional,
                            },
                            ty: Some(typed(&ctx, &p.ty, &p.nullable, &mscope)),
                            optional: p.has_default,
                            default: p.default.clone().filter(|_| p.has_default),
                        }
                    })
                    .collect();
                if !in_params.is_empty() {
                    s.ext.insert("in_params".into(), json!(in_params));
                }
                let returns = if is_callable {
                    m.return_type
                        .as_deref()
                        .filter(|r| *r != "System.Void")
                        .map(|r| typed(&ctx, r, &m.return_nullable, &mscope))
                } else {
                    None
                };
                s.signature = Some(Signature {
                    params,
                    returns,
                    throws: vec![],
                });
            }
            if let Some(ty) = &m.ty {
                s.ty = Some(typed(&ctx, ty, &m.nullable, &mscope));
            }
            if matches!(kind, Kind::Constant | Kind::EnumCase) {
                s.value = m.constant_value.clone();
            } else if let Some(v) = &m.constant_value {
                s.value = Some(v.clone());
            }
            if m.kind == "property" || m.kind == "indexer" {
                s.ext.insert("getter".into(), json!(m.getter));
                s.ext.insert("setter".into(), json!(m.setter));
                if m.setter_is_init {
                    s.ext.insert("init_only".into(), json!(true));
                }
            }
            if m.is_async {
                s.ext.insert("async".into(), json!(true));
            }
            if m.is_extension {
                s.ext.insert("extension".into(), json!(true));
            }
            if m.kind == "operator" {
                s.ext.insert("operator".into(), json!(true));
            }
            s.deprecated = deprecation(&m.obsolete, &m.attributes);
            s.internal = hidden_from_editor(&m.attributes);
            s.docs = m.doc.clone().filter(|d| !d.is_empty());
            s.annotations = m.attributes.iter().map(annotation).collect();
            symbols.push(s);
        }
    }

    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    let mut seen = BTreeSet::new();
    let mut unique = Vec::with_capacity(symbols.len());
    for s in symbols {
        if seen.insert(s.id.clone()) {
            unique.push(s);
        } else {
            unresolved.push(Unresolved {
                symbol: Some(s.id.clone()),
                reason: "duplicate symbol id, later occurrence dropped".into(),
            });
        }
    }
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));

    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "dotnet".into(),
        package: dump.assembly.clone(),
        source: SourceInfo {
            tool: "ApiDump (System.Reflection.MetadataLoadContext)".into(),
            tool_version: None,
            format_version: Some(dump.schema.clone()),
        },
        symbols: unique,
        unresolved,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../samples/dotnet/api.sample.json");

    fn snap() -> Snapshot {
        adapt(SAMPLE).unwrap()
    }

    fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
        s.symbols
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("missing {id}"))
    }

    #[test]
    fn counts_and_header() {
        let s = snap();
        assert_eq!(s.language, "dotnet");
        assert_eq!(s.package, "Zitadel.Client");
        assert_eq!(
            s.source.format_version.as_deref(),
            Some("dotnet-api-dump/1")
        );
        let n = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
        assert_eq!(n(Kind::Class), 18);
        assert_eq!(n(Kind::Interface), 3);
        assert_eq!(n(Kind::Enum), 3);
        assert_eq!(n(Kind::Method), 92);
        assert_eq!(n(Kind::Property), 43);
        assert_eq!(n(Kind::Constructor), 20);
        assert_eq!(n(Kind::EnumCase), 25);
        assert_eq!(n(Kind::Constant), 1);
        assert_eq!(s.symbols.len(), 24 + 181);
        let ids: Vec<_> = s.symbols.iter().map(|x| x.id.clone()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(ids, sorted);
    }

    #[test]
    fn async_method_fully_mapped() {
        let s = snap();
        let m = get(
            &s,
            "Zitadel.Client.Api.ActionServiceApi#ActivatePublicKeyAsync(Zitadel.Client.Models.ActionServiceActivatePublicKeyRequest)",
        );
        assert_eq!(m.kind, Kind::Method);
        assert_eq!(m.name, "ActivatePublicKeyAsync");
        assert_eq!(
            m.parent.as_deref(),
            Some("Zitadel.Client.Api.ActionServiceApi")
        );
        assert_eq!(m.visibility, Visibility::Public);
        assert_eq!(m.docs.as_deref(), Some("Activate Public Key"));
        assert_eq!(m.ext["async"], json!(true));
        let sig = m.signature.as_ref().unwrap();
        assert_eq!(sig.params.len(), 1);
        let p = &sig.params[0];
        assert_eq!(p.name, "actionServiceActivatePublicKeyRequest");
        assert_eq!(p.kind, ParamKind::Positional);
        assert!(!p.optional);
        let pt = p.ty.as_ref().unwrap();
        assert_eq!(pt.origin, Origin::Internal);
        assert_eq!(pt.nullable, Some(false));
        let r = sig.returns.as_ref().unwrap();
        assert_eq!(
            r.text,
            "System.Threading.Tasks.Task<Zitadel.Client.Models.ActionServiceActivatePublicKeyResponse>"
        );
        assert_eq!(r.origin, Origin::Builtin);
        assert_eq!(r.args.len(), 1);
        assert_eq!(r.args[0].origin, Origin::Internal);
    }

    #[test]
    fn nested_generic_args_parsed() {
        let s = snap();
        let m = get(
            &s,
            "Zitadel.Client.Api.ActionServiceApi#ActivatePublicKeyWithHttpInfoAsync(Zitadel.Client.Models.ActionServiceActivatePublicKeyRequest)",
        );
        let r = m.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(
            r.args[0].text,
            "Zitadel.Client.ApiResult<Zitadel.Client.Models.ActionServiceActivatePublicKeyResponse>"
        );
        assert_eq!(
            r.args[0].target.as_deref(),
            Some("Zitadel.Client.ApiResult`1")
        );
        assert_eq!(r.args[0].args.len(), 1);
    }

    #[test]
    fn generic_class_and_params() {
        let s = snap();
        let c = get(&s, "Zitadel.Client.Auth.OAuthAuthenticatorBuilder`1");
        assert_eq!(c.name, "OAuthAuthenticatorBuilder");
        assert_eq!(c.modifiers, vec!["abstract"]);
        assert_eq!(c.type_params[0].name, "T");
        assert_eq!(
            c.type_params[0].bounds[0].text,
            "Zitadel.Client.Auth.OAuthAuthenticatorBuilder<T>"
        );
        let m = get(
            &s,
            "Zitadel.Client.Auth.OAuthAuthenticatorBuilder`1#Scopes(System.String[])",
        );
        let sig = m.signature.as_ref().unwrap();
        assert_eq!(sig.params[0].kind, ParamKind::Variadic);
        assert_eq!(
            sig.params[0].ty.as_ref().unwrap().args[0].text,
            "System.String"
        );
        let r = sig.returns.as_ref().unwrap();
        assert_eq!(r.text, "T");
        assert_eq!(r.origin, Origin::TypeParam);
        assert_eq!(r.target, None);
    }

    #[test]
    fn generic_parameter_reference_is_type_param() {
        let s = snap();
        let b = get(&s, "Zitadel.Client.Auth.OAuthAuthenticatorBuilder`1");
        let bound = &b.type_params[0].bounds[0];
        assert_eq!(bound.origin, Origin::Internal);
        assert_eq!(bound.args.len(), 1);
        assert_eq!(bound.args[0].text, "T");
        assert_eq!(bound.args[0].origin, Origin::TypeParam);
        assert_eq!(bound.args[0].target, None);
        let m = get(
            &s,
            "Zitadel.Client.Auth.OAuthAuthenticatorBuilder`1#Scopes(System.String[])",
        );
        let r = m.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(r.origin, Origin::TypeParam);
    }

    #[test]
    fn own_package_type_missing_from_dump_is_internal() {
        let s = snap();
        assert!(
            !s.symbols
                .iter()
                .any(|x| x.id == "Zitadel.Client.Api.BaseApi")
        );
        let cls = get(&s, "Zitadel.Client.Api.ActionServiceApi");
        let base = &cls.supertypes[0].ty;
        assert_eq!(base.text, "Zitadel.Client.Api.BaseApi");
        assert_eq!(base.origin, Origin::Internal);
        assert_eq!(base.target, None);
    }

    #[test]
    fn foreign_builtin_type_stays_builtin() {
        let s = snap();
        let m = get(
            &s,
            "Zitadel.Client.Auth.OAuthAuthenticatorBuilder`1#Scopes(System.String[])",
        );
        let p = m.signature.as_ref().unwrap().params[0].ty.as_ref().unwrap();
        assert_eq!(p.origin, Origin::Builtin);
        assert_eq!(p.target, None);
        assert_eq!(p.args[0].origin, Origin::Builtin);
    }

    #[test]
    fn own_missing_generic_and_foreign_types_classified() {
        let raw = r#"{"schema":"dotnet-api-dump/1","assembly":"Acme.Lib","types":[
          {"kind":"class","name":"Known","fullName":"Acme.Lib.Known","visibility":"public","members":[
            {"kind":"method","name":"Pick","visibility":"public","generics":[{"name":"K","variance":"","constraints":[]}],
             "parameters":[{"name":"a","type":"Acme.Lib.Missing","modifier":""},
                           {"name":"b","type":"Acme.Lib.Known","modifier":""},
                           {"name":"c","type":"Newtonsoft.Json.Linq.JToken","modifier":""},
                           {"name":"d","type":"System.Collections.Generic.List<K>","modifier":""},
                           {"name":"e","type":"Acme.Lib.Missing<K>","modifier":""}],
             "returnType":"K?","returnNullable":"annotated"}]}]}"#;
        let s = adapt(raw).unwrap();
        let sig = get(&s, "Acme.Lib.Known#Pick``1(Acme.Lib.Missing,Acme.Lib.Known,Newtonsoft.Json.Linq.JToken,System.Collections.Generic.List<K>,Acme.Lib.Missing<K>)").signature.as_ref().unwrap();
        let t = |i: usize| sig.params[i].ty.as_ref().unwrap();
        assert_eq!((t(0).origin, t(0).target.clone()), (Origin::Internal, None));
        assert_eq!(
            (t(1).origin, t(1).target.clone()),
            (Origin::Internal, Some("Acme.Lib.Known".into()))
        );
        assert_eq!(t(2).origin, Origin::External);
        assert_eq!(t(2).target, None);
        assert_eq!(t(3).origin, Origin::Builtin);
        assert_eq!(t(3).args[0].origin, Origin::TypeParam);
        assert_eq!(t(4).origin, Origin::Internal);
        assert_eq!(t(4).target, None);
        assert_eq!(t(4).args[0].origin, Origin::TypeParam);
        assert_eq!(t(4).args[0].target, None);
        let r = sig.returns.as_ref().unwrap();
        assert_eq!(r.origin, Origin::TypeParam);
        assert_eq!(r.nullable, Some(true));
    }

    #[test]
    fn defaults_and_nullability() {
        let s = snap();
        let c = get(
            &s,
            "Zitadel.Client.Configuration#.ctor(System.String,System.Collections.Generic.Dictionary<System.String,System.String>)",
        );
        assert_eq!(c.kind, Kind::Constructor);
        let ps = &c.signature.as_ref().unwrap().params;
        assert!(ps[0].optional);
        assert_eq!(ps[0].default.as_deref(), Some("\"https://zitadel.com\""));
        assert_eq!(ps[1].ty.as_ref().unwrap().nullable, Some(true));
    }

    #[test]
    fn enum_and_constants() {
        let s = snap();
        let e = get(
            &s,
            "Zitadel.Client.Models.ActionServiceConnectError.CodeEnum",
        );
        assert_eq!(e.kind, Kind::Enum);
        assert_eq!(
            e.parent.as_deref(),
            Some("Zitadel.Client.Models.ActionServiceConnectError")
        );
        assert!(e.supertypes.is_empty());
        assert_eq!(e.ext["underlying_type"], json!("System.Int32"));
        let c = get(
            &s,
            "Zitadel.Client.Models.ActionServiceConnectError.CodeEnum#Unknown",
        );
        assert_eq!(c.kind, Kind::EnumCase);
        assert_eq!(c.value.as_deref(), Some("1"));
        let k = get(&s, "Zitadel.Client.Auth.OAuthAuthenticator#DefaultScope");
        assert_eq!(k.kind, Kind::Constant);
        assert!(k.value.as_deref().unwrap().starts_with("\"openid"));
    }

    #[test]
    fn properties_and_interfaces() {
        let s = snap();
        let p = get(
            &s,
            "Zitadel.Client.Models.ActionServiceActivatePublicKeyRequest#TargetId",
        );
        assert_eq!(p.kind, Kind::Property);
        assert_eq!(p.ty.as_ref().unwrap().nullable, Some(true));
        assert_eq!(p.ext["setter"], json!("public"));
        assert_eq!(
            p.annotations[0],
            "System.Text.Json.Serialization.JsonPropertyNameAttribute(\"targetId\")"
        );
        let i = get(&s, "Zitadel.Client.Auth.IAuthenticator");
        assert_eq!(i.kind, Kind::Interface);
        let cls = get(&s, "Zitadel.Client.Api.ActionServiceApi");
        assert_eq!(cls.supertypes[0].relation, "extends");
        assert_eq!(cls.supertypes[0].ty.text, "Zitadel.Client.Api.BaseApi");
    }

    #[test]
    fn visibility_and_obsolete_mapping() {
        let raw = r#"{"schema":"dotnet-api-dump/1","assembly":"A","types":[
          {"kind":"class","name":"Outer","fullName":"A.Outer","visibility":"internal","modifiers":["sealed"],"members":[]},
          {"kind":"class","name":"In","fullName":"A.Outer.In","declaringType":"A.Outer","visibility":"public","members":[
            {"kind":"method","name":"M","visibility":"protected","parameters":[],"returnType":"System.Void",
             "obsolete":"use N","attributes":[{"type":"System.ObsoleteAttribute","args":["\"use N\"","True"],"named":{}}]},
            {"kind":"method","name":"<Clone>$","visibility":"public","parameters":[]}]},
          {"kind":"class","name":"P","fullName":"A.P","visibility":"public","members":[
            {"kind":"method","name":"Q","visibility":"protected internal","parameters":[
              {"name":"x","type":"System.Int32","modifier":"in"}],"returnType":"System.Int32?"}]}]}"#;
        let s = adapt(raw).unwrap();
        assert_eq!(get(&s, "A.Outer").visibility, Visibility::Internal);
        assert_eq!(get(&s, "A.Outer.In").visibility, Visibility::Internal);
        let m = get(&s, "A.Outer.In#M()");
        assert_eq!(m.visibility, Visibility::Internal);
        let d = m.deprecated.as_ref().unwrap();
        assert_eq!(d.message.as_deref(), Some("use N"));
        assert!(d.for_removal);
        assert!(m.signature.as_ref().unwrap().returns.is_none());
        assert!(!s.symbols.iter().any(|x| x.name.contains('<')));
        let q = get(&s, "A.P#Q(in System.Int32)");
        assert_eq!(q.visibility, Visibility::Protected);
        assert_eq!(q.ext["accessibility"], json!("protected internal"));
        assert_eq!(
            q.signature.as_ref().unwrap().params[0].kind,
            ParamKind::ByRef
        );
        assert_eq!(
            q.signature
                .as_ref()
                .unwrap()
                .returns
                .as_ref()
                .unwrap()
                .nullable,
            Some(true)
        );
    }

    #[test]
    fn errors_on_malformed_input() {
        assert!(adapt("not json").is_err());
        assert!(adapt(r#"{"schema":"other/1","assembly":"A","types":[]}"#).is_err());
    }

    const LEAK: &str = include_str!("../../samples/dotnet/leakdemo.json");

    #[test]
    fn leak_demo_hidden_type_is_flagged_internal() {
        let s = adapt(LEAK).unwrap();
        let p = get(&s, "Demo.Lib.Internal.Plumbing");
        assert!(p.internal, "EditorBrowsable(Never) must set internal");
        assert_eq!(
            get(&s, "Demo.Lib.Internal.Cache").visibility,
            Visibility::Internal
        );
    }

    #[test]
    fn leak_demo_peek_returns_hidden_type() {
        let s = adapt(LEAK).unwrap();
        let peek = get(&s, "Demo.Lib.Client#Peek()");
        assert_eq!(peek.visibility, Visibility::Public);
        let ret = peek.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(ret.text, "Demo.Lib.Internal.Plumbing");
        assert_eq!(ret.origin, Origin::Internal);
        assert_eq!(ret.target.as_deref(), Some("Demo.Lib.Internal.Plumbing"));
    }

    #[test]
    fn leak_demo_internal_member_is_kept_with_visibility() {
        let s = adapt(LEAK).unwrap();
        assert_eq!(
            get(&s, "Demo.Lib.Client#Warm()").visibility,
            Visibility::Internal
        );
    }

    #[test]
    fn leak_demo_dependency_type_is_external() {
        let s = adapt(LEAK).unwrap();
        let ret = get(&s, "Demo.Lib.Client#GetHeaders()")
            .signature
            .clone()
            .unwrap()
            .returns
            .unwrap();
        assert_eq!(ret.text, "Dep.Headers");
        assert_eq!(ret.origin, Origin::External);
        assert!(s.symbols.iter().all(|x| x.id != "Dep.Headers"));
    }

    #[test]
    fn leak_demo_transport_interface_is_exposed() {
        let s = adapt(LEAK).unwrap();
        assert_eq!(get(&s, "Demo.Lib.ITransport").kind, Kind::Interface);
        let ctor = get(&s, "Demo.Lib.Client#.ctor(Demo.Lib.ITransport)");
        assert_eq!(
            ctor.signature.as_ref().unwrap().params[0]
                .ty
                .as_ref()
                .unwrap()
                .target
                .as_deref(),
            Some("Demo.Lib.ITransport")
        );
    }

    #[test]
    fn dropped_fields_are_kept_in_ext() {
        let s = snap();
        let ctor = s
            .symbols
            .iter()
            .find(|x| x.ext.get("kind") == Some(&json!("constructor")))
            .unwrap();
        assert_eq!(ctor.ext["visibility"], json!("public"));
        assert!(ctor.ext["id"].as_str().unwrap().starts_with("M:"));
        let any_nullable = s
            .symbols
            .iter()
            .any(|x| x.ext.contains_key("returnNullable"));
        assert!(any_nullable);
    }
}
