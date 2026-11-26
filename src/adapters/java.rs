//! Adapter for the `java-api/1` JSON emitted by `extractors/java/JsonDoclet.java`.
//!
//! Decisions:
//! - Ids are built from names only: types use the qualified name (`com.x.Outer.Inner`), members
//!   use `Type#name(erasedParamTypes)`, fields/constants/enum constants/record components use
//!   `Type#name`. Generics are stripped from the parameter list so a generic-only change does not
//!   change identity.
//! - Nested types arrive as separate entries; `parent` is the enclosing type (qualified name minus
//!   its last segment) when `nesting` is `MEMBER`.
//! - Visibility is taken from the modifiers: `public`/`protected`/`private` map directly and a
//!   member with no visibility word (package-private) maps to `Internal`. Visibility words are removed from
//!   `modifiers`.
//! - Records map to `Kind::Class` with `ext.java_kind = "record"`; record components map to
//!   `Kind::Property` with `ext.record_component = true`. Enum constants carry `ext.ordinal`.
//! - Implicit supertypes (`Object`, `Enum`, `Record`) are not reported; `permits` goes to `ext`.
//!   A sole `java.lang.Object` type-parameter bound is dropped as implicit.
//! - `static final` fields with a constant value become `Kind::Constant` with `value`.
//! - Annotation element defaults are stored in `value`.
//! - `deprecated` is built from the flag, `@Deprecated(since, forRemoval)` and the `@deprecated`
//!   doc tag (message). `internal` is set for an `@...Internal` annotation or an `@hidden` /
//!   `@internal` doc tag.
//! - Parameter annotations have no slot and go to `ext.param_annotations`; `@Nullable` sets
//!   `TypeRef.nullable`, primitives are non-nullable.
//! - Type origin: a type variable in scope (declared by the symbol, an enclosing type, or the
//!   enclosing method) is `TypeParam` with no `target`; primitives and `java.*`/`jdk.*` are Builtin;
//!   names in the dump are Internal (with `target`); qualified names under the analysed package
//!   that the dump does not list are Internal without `target` (the dump may be a subset); other
//!   qualified names are External; bare names that are not in scope stay Unknown.
//! - Inherited members are NOT flattened (the tool lists declared members only and most supertypes
//!   are external); each type with a non-JDK external supertype is recorded in `unresolved`.
//! - `package` is the longest common package prefix of the top-level types.
use crate::model::*;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct Doc {
    format: String,
    #[serde(default)]
    types: Vec<JType>,
}

#[derive(Deserialize, Default)]
struct JTypeParam {
    name: String,
    #[serde(default)]
    bounds: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JType {
    kind: String,
    qualified_name: String,
    #[serde(default)]
    nesting: String,
    #[serde(default)]
    modifiers: Vec<String>,
    #[serde(default)]
    annotations: Vec<String>,
    #[serde(default)]
    deprecated: bool,
    doc: Option<String>,
    #[serde(default)]
    type_parameters: Vec<JTypeParam>,
    superclass: Option<String>,
    #[serde(default)]
    interfaces: Vec<String>,
    #[serde(default)]
    permits: Vec<String>,
    #[serde(default)]
    members: Vec<JMember>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JParam {
    name: String,
    #[serde(rename = "type")]
    ty: String,
    #[serde(default)]
    annotations: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JMember {
    kind: String,
    name: String,
    #[serde(default)]
    modifiers: Vec<String>,
    #[serde(default)]
    annotations: Vec<String>,
    #[serde(default)]
    deprecated: bool,
    doc: Option<String>,
    #[serde(default)]
    type_parameters: Vec<JTypeParam>,
    return_type: Option<String>,
    #[serde(default)]
    var_args: bool,
    default_value: Option<String>,
    #[serde(default)]
    parameters: Vec<JParam>,
    #[serde(default)]
    throws: Vec<String>,
    #[serde(rename = "type")]
    ty: Option<String>,
    constant_value: Option<String>,
}

#[derive(Clone)]
struct Ctx {
    /// Qualified names of every type in the dump.
    types: BTreeSet<String>,
    /// Root namespace of the analysed package; qualified names under it are Internal.
    package: String,
    /// Type parameter names declared by each type in the dump, keyed by qualified name.
    decl: BTreeMap<String, Vec<String>>,
    /// Type parameter names in scope at the current position.
    vars: Vec<String>,
}

const PRIMS: &[&str] = &[
    "int", "long", "short", "byte", "char", "boolean", "float", "double", "void",
];

/// Convert the raw java tool output into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let doc: Doc = serde_json::from_str(input).context("invalid java api json")?;
    if !doc.format.starts_with("java-api/") {
        bail!("unsupported java api format {:?}", doc.format);
    }
    let root = Ctx {
        types: doc.types.iter().map(|t| t.qualified_name.clone()).collect(),
        package: common_package(&doc.types),
        decl: doc
            .types
            .iter()
            .map(|t| {
                let vars = t.type_parameters.iter().map(|p| p.name.clone()).collect();
                (t.qualified_name.clone(), vars)
            })
            .collect(),
        vars: vec![],
    };
    let mut symbols = Vec::new();
    let mut unresolved = Vec::new();
    for t in &doc.types {
        adapt_type(t, &root, &mut symbols, &mut unresolved);
    }
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "java".into(),
        package: root.package,
        source: SourceInfo {
            tool: "javadoc-json-doclet".into(),
            tool_version: None,
            format_version: doc.format.strip_prefix("java-api/").map(str::to_string),
        },
        symbols,
        unresolved,
    })
}

fn package_of(qn: &str) -> String {
    qn.split('.')
        .take_while(|s| !s.chars().next().is_some_and(char::is_uppercase))
        .collect::<Vec<_>>()
        .join(".")
}

fn common_package(types: &[JType]) -> String {
    let mut common: Option<Vec<String>> = None;
    for t in types.iter().filter(|t| t.nesting != "MEMBER") {
        let p: Vec<String> = package_of(&t.qualified_name)
            .split('.')
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();
        common = Some(match common {
            None => p,
            Some(c) => c
                .iter()
                .zip(&p)
                .take_while(|(a, b)| a == b)
                .map(|(a, _)| a.clone())
                .collect(),
        });
    }
    common.unwrap_or_default().join(".")
}

fn split_vis(mods: &[String]) -> (Visibility, Vec<String>) {
    let vis = if mods.iter().any(|m| m == "public") {
        Visibility::Public
    } else if mods.iter().any(|m| m == "protected") {
        Visibility::Protected
    } else if mods.iter().any(|m| m == "private") {
        Visibility::Private
    } else {
        Visibility::Internal
    };
    let rest = mods
        .iter()
        .filter(|m| !matches!(m.as_str(), "public" | "protected" | "private"))
        .cloned()
        .collect();
    (vis, rest)
}

fn doc_tag(doc: &str, tag: &str) -> Option<String> {
    let mut out: Option<String> = None;
    for line in doc.lines() {
        let l = line.trim();
        match (&mut out, l.strip_prefix(tag)) {
            (None, Some(rest)) => out = Some(rest.trim().to_string()),
            (Some(_), _) if l.starts_with('@') => break,
            (Some(s), _) if !l.is_empty() => {
                s.push(' ');
                s.push_str(l);
            }
            _ => {}
        }
    }
    out
}

fn annotation_arg(anno: &str, key: &str) -> Option<String> {
    let i = anno.find(&format!("{key}="))? + key.len() + 1;
    let rest = &anno[i..];
    let end = rest.find([',', ')']).unwrap_or(rest.len());
    Some(rest[..end].trim().trim_matches('"').to_string())
}

fn deprecation(flag: bool, annos: &[String], doc: &Option<String>) -> Option<Deprecation> {
    let anno = annos
        .iter()
        .find(|a| a.starts_with("@java.lang.Deprecated"));
    if !flag && anno.is_none() {
        return None;
    }
    Some(Deprecation {
        message: doc
            .as_deref()
            .and_then(|d| doc_tag(d, "@deprecated"))
            .filter(|s| !s.is_empty()),
        since: anno.and_then(|a| annotation_arg(a, "since")),
        for_removal: anno
            .and_then(|a| annotation_arg(a, "forRemoval"))
            .is_some_and(|v| v == "true"),
    })
}

fn is_internal(annos: &[String], doc: &Option<String>) -> bool {
    annos.iter().any(|a| {
        let name = a.split('(').next().unwrap_or("");
        name.ends_with(".Internal") || name.ends_with("Internal")
    }) || doc.as_deref().is_some_and(|d| {
        d.lines()
            .any(|l| matches!(l.trim(), "@hidden" | "@internal"))
    })
}

fn split_top(s: &str) -> Vec<&str> {
    let (mut depth, mut start, mut out) = (0i32, 0, vec![]);
    for (i, c) in s.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            ',' if depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(s[start..].trim());
    out
}

fn erase(s: &str) -> String {
    let (mut depth, mut out) = (0i32, String::new());
    for c in s.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            c if depth == 0 && !c.is_whitespace() => out.push(c),
            _ => {}
        }
    }
    out
}

fn parse_type(raw: &str, cx: &Ctx, nullable: bool) -> TypeRef {
    let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut t = parse_inner(&text, cx);
    let base = text.trim_end_matches("[]");
    if nullable {
        t.nullable = Some(true);
    } else if PRIMS.contains(&base) && base != "void" && base == text {
        t.nullable = Some(false);
    }
    t
}

fn parse_inner(text: &str, cx: &Ctx) -> TypeRef {
    let mut t = TypeRef::text(text);
    if let Some(elem) = text.strip_suffix("[]") {
        let e = parse_inner(elem, cx);
        t.origin = e.origin;
        t.target = e.target;
        t.args = e.args;
        return t;
    }
    if text.starts_with('?') {
        if let Some(b) = text
            .split_once(" extends ")
            .or_else(|| text.split_once(" super "))
        {
            let a = parse_inner(b.1, cx);
            t.origin = a.origin;
            t.args = vec![a];
        }
        return t;
    }
    let (base, args) = match text.find('<') {
        Some(i) if text.ends_with('>') => {
            let args = split_top(&text[i + 1..text.len() - 1]);
            (
                &text[..i],
                args.into_iter().map(|a| parse_inner(a, cx)).collect(),
            )
        }
        Some(_) => (text, vec![]),
        None => (text, vec![]),
    };
    t.args = args;
    let own_package = !cx.package.is_empty() && base.starts_with(&format!("{}.", cx.package));
    if cx.vars.iter().any(|v| v == base) {
        t.origin = Origin::TypeParam;
    } else if PRIMS.contains(&base) || base.starts_with("java.") || base.starts_with("jdk.") {
        t.origin = Origin::Builtin;
    } else if cx.types.contains(base) {
        t.origin = Origin::Internal;
        t.target = Some(base.to_string());
    } else if own_package {
        t.origin = Origin::Internal;
    } else if base.contains('.') {
        t.origin = Origin::External;
    }
    t
}

fn type_params(ps: &[JTypeParam], cx: &Ctx) -> Vec<TypeParam> {
    ps.iter()
        .map(|p| TypeParam {
            name: p.name.clone(),
            bounds: p
                .bounds
                .iter()
                .filter(|b| b.as_str() != "java.lang.Object")
                .map(|b| parse_type(b, cx, false))
                .collect(),
            variance: None,
            default: None,
        })
        .collect()
}

fn has_nullable(annos: &[String]) -> bool {
    annos
        .iter()
        .any(|a| a.split('(').next().unwrap_or("").ends_with("Nullable"))
}

/// Type parameters in scope for a type: its own and those of every enclosing type in the dump.
fn scope_vars(qn: &str, decl: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = qn;
    loop {
        if let Some(vars) = decl.get(rest) {
            out.extend(vars.iter().cloned());
        }
        match rest.rsplit_once('.') {
            Some((outer, _)) => rest = outer,
            None => break,
        }
    }
    out
}

fn adapt_type(t: &JType, root: &Ctx, out: &mut Vec<Symbol>, unresolved: &mut Vec<Unresolved>) {
    let id = t.qualified_name.clone();
    let name = id.rsplit('.').next().unwrap_or(&id).to_string();
    let kind = match t.kind.as_str() {
        "ENUM" => Kind::Enum,
        "INTERFACE" => Kind::Interface,
        "ANNOTATION_TYPE" => Kind::Annotation,
        "CLASS" | "RECORD" => Kind::Class,
        _ => {
            unresolved.push(Unresolved {
                symbol: Some(id.clone()),
                reason: format!("unknown type kind {}", t.kind),
            });
            Kind::Other
        }
    };
    let mut cx = Ctx {
        vars: scope_vars(&id, &root.decl),
        ..root.clone()
    };
    let mut s = Symbol::new(id.clone(), kind, name);
    if t.nesting == "MEMBER" {
        s.parent = id
            .rsplit_once('.')
            .map(|(p, _)| p.to_string())
            .filter(|p| cx.types.contains(p));
    }
    let (vis, mods) = split_vis(&t.modifiers);
    s.visibility = vis;
    s.modifiers = mods;
    s.type_params = type_params(&t.type_parameters, &cx);
    let rel = if kind == Kind::Interface {
        "extends"
    } else {
        "implements"
    };
    let implicit = |sc: &str| {
        sc == "java.lang.Object" || sc == "java.lang.Record" || sc.starts_with("java.lang.Enum<")
    };
    if let Some(sc) = t.superclass.as_deref().filter(|sc| !implicit(sc)) {
        s.supertypes.push(Supertype {
            relation: "extends".into(),
            ty: parse_type(sc, &cx, false),
        });
    }
    for i in &t.interfaces {
        s.supertypes.push(Supertype {
            relation: rel.into(),
            ty: parse_type(i, &cx, false),
        });
    }
    for st in &s.supertypes {
        if st.ty.origin == Origin::External {
            unresolved.push(Unresolved {
                symbol: Some(id.clone()),
                reason: format!(
                    "inherited members from external supertype {} are not listed",
                    st.ty.text
                ),
            });
        }
    }
    s.deprecated = deprecation(t.deprecated, &t.annotations, &t.doc);
    s.internal = is_internal(&t.annotations, &t.doc);
    s.docs = t.doc.clone();
    s.annotations = t.annotations.clone();
    s.ext
        .insert("java_kind".into(), json!(t.kind.to_lowercase()));
    s.ext.insert("kind".into(), json!(t.kind));
    s.ext.insert("nesting".into(), json!(t.nesting));
    s.ext.insert("modifiers".into(), json!(t.modifiers));
    if let Some(sc) = &t.superclass {
        s.ext.insert("superclass".into(), json!(sc));
    }
    if !t.permits.is_empty() {
        s.ext.insert("permits".into(), json!(t.permits));
    }
    out.push(s);

    let mut ordinal = 0;
    for m in &t.members {
        let ord = if m.kind == "ENUM_CONSTANT" {
            ordinal += 1;
            Some(ordinal - 1)
        } else {
            None
        };
        if let Some(sym) = adapt_member(m, &id, &mut cx, ord, unresolved) {
            out.push(sym);
        }
    }
}

fn adapt_member(
    m: &JMember,
    parent: &str,
    cx: &mut Ctx,
    ordinal: Option<usize>,
    unresolved: &mut Vec<Unresolved>,
) -> Option<Symbol> {
    let (vis, mods) = split_vis(&m.modifiers);
    let outer_vars = cx.vars.clone();
    cx.vars
        .extend(m.type_parameters.iter().map(|p| p.name.clone()));
    let nul = has_nullable(&m.annotations);
    let mut s;
    match m.kind.as_str() {
        "METHOD" | "CONSTRUCTOR" => {
            let is_ctor = m.kind == "CONSTRUCTOR";
            let params: Vec<String> = m.parameters.iter().map(|p| erase(&p.ty)).collect();
            let id = format!("{parent}#{}({})", m.name, params.join(","));
            let kind = if is_ctor {
                Kind::Constructor
            } else {
                Kind::Method
            };
            let name = if is_ctor {
                parent.rsplit('.').next().unwrap_or(parent).to_string()
            } else {
                m.name.clone()
            };
            s = Symbol::new(id, kind, name);
            let n = m.parameters.len();
            let mut pann = serde_json::Map::new();
            let ps = m
                .parameters
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    if !p.annotations.is_empty() {
                        pann.insert(p.name.clone(), json!(p.annotations));
                    }
                    let variadic = m.var_args && i + 1 == n;
                    Param {
                        name: p.name.clone(),
                        kind: if variadic {
                            ParamKind::Variadic
                        } else {
                            ParamKind::Positional
                        },
                        ty: Some(parse_type(&p.ty, cx, has_nullable(&p.annotations))),
                        optional: variadic,
                        default: None,
                    }
                })
                .collect();
            if !pann.is_empty() {
                s.ext
                    .insert("param_annotations".into(), Value::Object(pann));
            }
            s.signature = Some(Signature {
                params: ps,
                returns: if is_ctor {
                    None
                } else {
                    m.return_type.as_deref().map(|r| parse_type(r, cx, nul))
                },
                throws: m.throws.iter().map(|t| parse_type(t, cx, false)).collect(),
            });
            s.type_params = type_params(&m.type_parameters, cx);
            s.value = m.default_value.clone();
        }
        "FIELD" | "ENUM_CONSTANT" | "RECORD_COMPONENT" => {
            let id = format!("{parent}#{}", m.name);
            let kind = match m.kind.as_str() {
                "ENUM_CONSTANT" => Kind::EnumCase,
                "RECORD_COMPONENT" => Kind::Property,
                _ if m.constant_value.is_some()
                    && mods.iter().any(|x| x == "static")
                    && mods.iter().any(|x| x == "final") =>
                {
                    Kind::Constant
                }
                _ => Kind::Field,
            };
            s = Symbol::new(id, kind, m.name.clone());
            s.ty = m.ty.as_deref().map(|t| parse_type(t, cx, nul));
            s.value = m.constant_value.clone();
            if m.kind == "RECORD_COMPONENT" {
                s.ext.insert("record_component".into(), json!(true));
            }
            if let Some(o) = ordinal {
                s.ext.insert("ordinal".into(), json!(o));
            }
        }
        other => {
            unresolved.push(Unresolved {
                symbol: Some(format!("{parent}#{}", m.name)),
                reason: format!("unknown member kind {other}"),
            });
            cx.vars = outer_vars;
            return None;
        }
    }
    cx.vars = outer_vars;
    s.parent = Some(parent.to_string());
    s.ext.insert("kind".into(), json!(m.kind));
    s.ext.insert("modifiers".into(), json!(m.modifiers));
    if let Some(r) = &m.return_type {
        s.ext.insert("returnType".into(), json!(r));
    }
    if m.var_args {
        s.ext.insert("varArgs".into(), json!(true));
    }
    s.visibility = vis;
    s.modifiers = mods;
    s.deprecated = deprecation(m.deprecated, &m.annotations, &m.doc);
    s.internal = is_internal(&m.annotations, &m.doc);
    s.docs = m.doc.clone();
    s.annotations = m.annotations.clone();
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../samples/java/api-sample.json");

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
    fn counts_and_package() {
        let s = snap();
        assert_eq!(s.symbols.len(), 56);
        assert_eq!(s.symbols.iter().filter(|x| x.kind == Kind::Enum).count(), 2);
        assert_eq!(
            s.symbols
                .iter()
                .filter(|x| x.kind == Kind::EnumCase)
                .count(),
            7
        );
        assert_eq!(
            s.symbols
                .iter()
                .filter(|x| x.kind == Kind::Constructor)
                .count(),
            3
        );
        assert_eq!(s.package, "com.zitadel");
        assert_eq!(s.language, "java");
        assert!(s.symbols.windows(2).all(|w| w[0].id <= w[1].id));
    }

    #[test]
    fn generic_method_fully_checked() {
        let s = snap();
        let m = get(
            &s,
            "com.zitadel.ObjectSerializer#resolveOneOf(java.lang.String,java.util.List)",
        );
        assert_eq!(m.kind, Kind::Method);
        assert_eq!(m.visibility, Visibility::Public);
        assert_eq!(m.parent.as_deref(), Some("com.zitadel.ObjectSerializer"));
        assert_eq!(m.type_params.len(), 1);
        assert_eq!(m.type_params[0].name, "T");
        assert!(m.type_params[0].bounds.is_empty());
        let sig = m.signature.as_ref().unwrap();
        assert_eq!(sig.params.len(), 2);
        let c = &sig.params[1];
        assert_eq!(c.name, "candidates");
        let ty = c.ty.as_ref().unwrap();
        assert_eq!(ty.origin, Origin::Builtin);
        assert_eq!(ty.args.len(), 1);
        let f = &ty.args[0];
        assert_eq!(f.args.len(), 2);
        assert_eq!(f.args[0].text, "java.lang.String");
        assert_eq!(f.args[1].text, "T");
        assert_eq!(f.args[1].origin, Origin::TypeParam);
        assert_eq!(f.args[1].target, None);
        assert_eq!(sig.returns.as_ref().unwrap().text, "T");
    }

    #[test]
    fn varargs_nested_builder_and_internal_targets() {
        let s = snap();
        let b = "com.zitadel.auth.OAuthAuthenticator.OAuthAuthenticatorBuilder";
        let t = get(&s, b);
        assert_eq!(t.visibility, Visibility::Protected);
        assert_eq!(t.parent, None);
        assert_eq!(t.modifiers, vec!["abstract", "static"]);
        assert_eq!(t.type_params[0].bounds[0].target.as_deref(), Some(b));
        assert_eq!(t.type_params[0].bounds[0].origin, Origin::Internal);
        let m = get(&s, &format!("{b}#scopes(java.lang.String[])"));
        let p = &m.signature.as_ref().unwrap().params[0];
        assert_eq!(p.kind, ParamKind::Variadic);
        assert!(p.optional);
        assert_eq!(m.ext["varArgs"], json!(true));
        assert_eq!(m.ext["kind"], json!("METHOD"));
        assert_eq!(m.ext["returnType"], json!("T"));
    }

    #[test]
    fn enum_record_constant_and_supertypes() {
        let s = snap();
        let e = get(
            &s,
            "com.zitadel.model.OrganizationServiceGender#GENDER_FEMALE",
        );
        assert_eq!(e.kind, Kind::EnumCase);
        assert_eq!(e.ext["ordinal"], json!(1));
        assert!(
            get(&s, "com.zitadel.model.OrganizationServiceGender")
                .supertypes
                .is_empty()
        );
        let c = get(&s, "com.zitadel.ObjectSerializer#MAX_JSON_DEPTH");
        assert_eq!(c.kind, Kind::Constant);
        assert_eq!(c.value.as_deref(), Some("1000"));
        assert_eq!(c.ty.as_ref().unwrap().nullable, Some(false));
        let r = get(&s, "com.zitadel.ApiResult#data");
        assert_eq!(r.kind, Kind::Property);
        assert_eq!(r.ty.as_ref().unwrap().nullable, Some(true));
        let i = get(&s, "com.zitadel.ApiClient");
        assert_eq!(i.supertypes[0].relation, "extends");
        assert_eq!(i.supertypes[0].ty.origin, Origin::Builtin);
        let d = get(&s, "com.zitadel.ApiClient#close()");
        assert!(d.modifiers.contains(&"default".to_string()));
    }

    #[test]
    fn deprecation_and_internal() {
        let d = deprecation(
            false,
            &["@java.lang.Deprecated(since=\"2\", forRemoval=true)".into()],
            &Some(" x\n @deprecated use y\n".into()),
        )
        .unwrap();
        assert_eq!(d.since.as_deref(), Some("2"));
        assert!(d.for_removal);
        assert_eq!(d.message.as_deref(), Some("use y"));
        assert!(deprecation(false, &[], &None).is_none());
        assert!(is_internal(&["@com.x.Internal".into()], &None));
        assert!(!is_internal(&[], &Some("hi".into())));
        assert!(
            snap()
                .symbols
                .iter()
                .all(|s| s.deprecated.is_none() && !s.internal)
        );
    }

    #[test]
    fn type_parameter_references_are_typeparam() {
        let s = snap();
        let ret = get(
            &s,
            "com.zitadel.ObjectSerializer#resolveOneOf(java.lang.String,java.util.List)",
        )
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
        assert_eq!(ret.origin, Origin::TypeParam);
        assert_eq!(ret.target, None);
        let data = get(&s, "com.zitadel.ApiResult#data").ty.clone().unwrap();
        assert_eq!(data.origin, Origin::TypeParam);
        assert_eq!(data.target, None);
        // A member of a generic class uses the class-level parameter.
        let b = "com.zitadel.auth.OAuthAuthenticator.OAuthAuthenticatorBuilder";
        let scopes = get(&s, &format!("{b}#scopes(java.lang.String[])"));
        let ret = scopes.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(ret.origin, Origin::TypeParam);
        // The List outer type stays Builtin; the type parameter sits two levels down.
        let list = get(
            &s,
            "com.zitadel.ObjectSerializer#resolveOneOf(java.lang.String,java.util.List)",
        )
        .signature
        .as_ref()
        .unwrap()
        .params[1]
            .ty
            .as_ref()
            .unwrap();
        assert_eq!(list.origin, Origin::Builtin);
        assert_eq!(list.args[0].args[1].origin, Origin::TypeParam);
    }

    #[test]
    fn own_package_types_missing_from_dump_are_internal() {
        let s = snap();
        // `com.zitadel.auth.OpenId` is in the package but not in the dump.
        let b = "com.zitadel.auth.OAuthAuthenticator.OAuthAuthenticatorBuilder";
        let open_id = get(&s, &format!("{b}#openId")).ty.as_ref().unwrap();
        assert_eq!(open_id.text, "com.zitadel.auth.OpenId");
        assert_eq!(open_id.origin, Origin::Internal);
        assert_eq!(open_id.target, None);
        // `com.zitadel.ApiHttpResponse` is a return type missing from the dump.
        let send = get(
            &s,
            "com.zitadel.ApiClient#sendRequest(java.lang.String,java.lang.String,java.util.Map,java.lang.Object)",
        );
        let ret = send.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(ret.origin, Origin::Internal);
        assert_eq!(ret.target, None);
        // Types in the dump keep their target, including through an array.
        let values = get(&s, "com.zitadel.model.OrganizationServiceGender#values()");
        let arr = values.signature.as_ref().unwrap().returns.as_ref().unwrap();
        assert_eq!(arr.origin, Origin::Internal);
        assert_eq!(
            arr.target.as_deref(),
            Some("com.zitadel.model.OrganizationServiceGender")
        );
    }

    #[test]
    fn stdlib_and_foreign_types_keep_their_origin() {
        let s = snap();
        let send = get(
            &s,
            "com.zitadel.ApiClient#sendRequest(java.lang.String,java.lang.String,java.util.Map,java.lang.Object)",
        );
        let headers = send.signature.as_ref().unwrap().params[2]
            .ty
            .as_ref()
            .unwrap();
        assert_eq!(headers.origin, Origin::Builtin);
        assert_eq!(headers.args[0].origin, Origin::Builtin);
        let foreign = parse_inner(
            "org.example.Widget<T>",
            &Ctx {
                types: BTreeSet::new(),
                package: "com.zitadel".into(),
                decl: BTreeMap::new(),
                vars: vec!["T".into()],
            },
        );
        assert_eq!(foreign.origin, Origin::External);
        assert_eq!(foreign.args[0].origin, Origin::TypeParam);
        let bare = parse_inner(
            "Widget",
            &Ctx {
                types: BTreeSet::new(),
                package: "com.zitadel".into(),
                decl: BTreeMap::new(),
                vars: vec![],
            },
        );
        assert_eq!(bare.origin, Origin::Unknown);
    }

    #[test]
    fn errors() {
        assert!(adapt("not json").is_err());
        assert!(adapt(r#"{"format":"other/1","types":[]}"#).is_err());
        let s = adapt(r#"{"format":"java-api/1","types":[]}"#).unwrap();
        assert!(s.symbols.is_empty());
    }

    const LEAK: &str = include_str!("../../samples/java/leakdemo.json");

    #[test]
    fn leakdemo_hidden_type_is_internal() {
        let s = adapt(LEAK).unwrap();
        assert_eq!(s.package, "demo.lib");
        assert_eq!(
            get(&s, "demo.lib.Internals").visibility,
            Visibility::Internal
        );
        assert_eq!(get(&s, "demo.lib.Client").visibility, Visibility::Public);
        let peek = get(&s, "demo.lib.Client#peek()");
        assert_eq!(peek.visibility, Visibility::Public);
        let ret = peek
            .signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .expect("return type");
        assert_eq!(ret.text, "demo.lib.Internals");
        assert_eq!(ret.origin, Origin::Internal);
        assert_eq!(ret.target.as_deref(), Some("demo.lib.Internals"));
    }

    #[test]
    fn leakdemo_dependency_type_is_external() {
        let s = adapt(LEAK).unwrap();
        let ret = get(&s, "demo.lib.Client#headers()")
            .signature
            .clone()
            .unwrap()
            .returns
            .unwrap();
        assert_eq!(ret.text, "dep.Headers");
        assert_eq!(ret.origin, Origin::External);
        assert!(s.symbols.iter().all(|x| x.id != "dep.Headers"));
    }

    #[test]
    fn leakdemo_transport_interface_is_exposed() {
        let s = adapt(LEAK).unwrap();
        assert_eq!(get(&s, "demo.lib.Transport").kind, Kind::Interface);
        let ctor = get(&s, "demo.lib.Client#<init>(demo.lib.Transport)");
        assert_eq!(
            ctor.signature.as_ref().unwrap().params[0]
                .ty
                .as_ref()
                .unwrap()
                .target
                .as_deref(),
            Some("demo.lib.Transport")
        );
    }
}
