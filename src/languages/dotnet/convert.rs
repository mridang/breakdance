//! Converts the page items into raw nodes, then the raw nodes into the snapshot: the types, their
//! members, signatures, generic constraints, attributes, nullability and visibility.

use crate::languages::dotnet::ext::{self, Fact};
use crate::languages::dotnet::model::{
    Item, Lang, Node, ParamExt, RawAttr, RawParam, RawReturn, Syntax, TpId, TypeObj,
};
use crate::languages::dotnet::signature::{
    DeclSig, DelegateDecl, DocParam, Typed, VALUE_TYPES, accessors, c_param, clr_text,
    content_csharp, csharp, delegate_invoke, doc_params, enum_underlying, leading, leading_attrs,
    member_name, param_id, param_list, rank, skip_attrs, split_args, strip_arity, top_level_eq,
    type_variance, vis_of, where_clauses,
};
use crate::model::{
    Deprecation, Kind, Origin, Param, ParamKind, SCHEMA_VERSION, Signature, Snapshot, SourceInfo,
    Supertype, Symbol, TypeParam, TypeRef, Unresolved, Visibility,
};
use std::collections::{BTreeMap, BTreeSet};

/// The types a snapshot resolves names against: the package, the uids of every type read, and the
/// DocFX kind of each.
struct Ctx<'a> {
    /// The assembly the package is named after.
    assembly: &'a str,
    /// Every type uid read from the pages.
    known: BTreeSet<&'a str>,
    /// The DocFX kind of each type uid.
    kinds: BTreeMap<&'a str, &'a str>,
}

impl Ctx<'_> {
    /// Where a CLR base name comes from: a type parameter in scope, a type read from the pages, the
    /// package, the platform, another package or nowhere known. The uid is set when the name is a
    /// type read from the pages.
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

    /// Parses a CLR type text into a type reference, with its generic arguments and origin.
    fn parse(&self, text: &str, scope: &[String]) -> TypeRef {
        let text = text.trim();
        if let Some(inner) = text.strip_suffix('?') {
            return TypeRef {
                text: text.to_string(),
                nullable: Some(true),
                ..self.parse(inner, scope)
            };
        }
        if let Some(inner) = text.strip_suffix('*') {
            return TypeRef {
                origin: Origin::Builtin,
                args: vec![self.parse(inner, scope)],
                ..TypeRef::text(text)
            };
        }
        if text.ends_with(']')
            && let Some(open) = text.rfind('[')
            && text[open + 1..text.len() - 1].chars().all(|c| c == ',')
        {
            return TypeRef {
                origin: Origin::Builtin,
                args: vec![self.parse(&text[..open], scope)],
                ..TypeRef::text(text)
            };
        }
        let (base, args) = match text.find('<') {
            Some(lt) if text.ends_with('>') => {
                let args = split_args(&text[lt + 1..text.len() - 1]);
                (
                    format!("{}`{}", &text[..lt], args.len()),
                    args.iter().map(|a| self.parse(a, scope)).collect(),
                )
            }
            _ => (text.to_string(), vec![]),
        };
        let (origin, target) = self.origin(&base, scope);
        TypeRef {
            origin,
            target,
            args,
            ..TypeRef::text(text)
        }
    }

    /// Whether a type is a value type: a common CLR value type, or a struct or enum in the pages.
    fn is_value_type(&self, t: &TypeRef) -> bool {
        let base = t.text.split(['<', '?', '[', '*']).next().unwrap_or("");
        VALUE_TYPES.contains(&base)
            || t.target
                .as_deref()
                .and_then(|x| self.kinds.get(x))
                .is_some_and(|k| matches!(*k, "struct" | "enum"))
    }
}

/// The type parameters in scope: the enclosing types' (outermost first), then the declaration's
/// own, which are the generic method parameters.
#[derive(Clone, Default)]
struct Scope {
    /// The type parameters of the enclosing types and the type itself.
    tps: Vec<String>,
    /// The type parameters of the member itself.
    mps: Vec<String>,
}

impl Scope {
    /// Every type parameter name in scope, the type's first.
    fn names(&self) -> Vec<String> {
        self.tps.iter().chain(&self.mps).cloned().collect()
    }
}

/// The names of a list of type parameter references.
fn names_of(tps: &[TpId]) -> Vec<String> {
    tps.iter().map(|t| t.id.clone()).collect()
}

/// The type parameter names of an optional syntax block.
fn tparam_names(syntax: Option<&Syntax>) -> Vec<String> {
    syntax.map(|s| names_of(&s.type_params)).unwrap_or_default()
}

/// Converts a raw type object to a type reference, with its nullability read from the annotation
/// or the enclosing nullable context.
fn type_ref(c: &Ctx<'_>, obj: &TypeObj, scope: &Scope, context: Option<u8>) -> TypeRef {
    let annotated = csharp(&obj.full_name).trim_end().ends_with('?');
    let uid = obj
        .uid
        .strip_prefix("System.Nullable{")
        .and_then(|s| s.strip_suffix('}'))
        .unwrap_or(&obj.uid);
    let clr = clr_text(uid, &scope.tps, &scope.mps);
    let text = if annotated { format!("{clr}?") } else { clr };
    let t = c.parse(&text, &scope.names());
    let nullable = if annotated {
        Some(true)
    } else if c.is_value_type(&t) || t.origin == Origin::TypeParam {
        None
    } else if context == Some(1) {
        Some(false)
    } else {
        None
    };
    TypeRef { nullable, ..t }
}

/// The parameters of a callable, with by-ref keywords and defaults taken from the C# text.
struct Callable {
    /// The parameters in declaration order.
    params: Vec<Param>,
    /// The parameter ids that the member uid is built from.
    ids: Vec<String>,
    /// The names of the `in` parameters.
    in_params: Vec<String>,
    /// The extension facts of each parameter.
    param_ext: Vec<ParamExt>,
    /// Whether the C# parameter list agrees with the DocFX parameters.
    matched: bool,
}

/// One parameter of a callable, with the pieces the callable collects from it.
struct ParamPart {
    /// The parameter as the model holds it.
    param: Param,
    /// Its id in the member uid.
    id: String,
    /// Its name, when it is an `in` parameter.
    in_name: Option<String>,
    /// Its extension facts.
    ext: ParamExt,
}

/// Reads the parameters of a callable node, from its raw parameters and its C# declaration.
fn callable(c: &Ctx<'_>, node: &Node, scope: &Scope, context: Option<u8>) -> Callable {
    let raw: Vec<RawParam> = node
        .syntax
        .as_ref()
        .map(|s| s.parameters.clone())
        .unwrap_or_default();
    let (_, _, rest) = leading(skip_attrs(content_csharp(&node.syntax)));
    let cps: Vec<_> = param_list(rest)
        .map(|inner| split_args(inner).iter().map(|i| c_param(i)).collect())
        .unwrap_or_default();
    let matched = cps.len() == raw.len();
    let parts: Vec<ParamPart> = raw
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let cp = if matched {
                cps[i].clone()
            } else {
                Default::default()
            };
            let ty = p.ty.as_ref().map(|t| type_ref(c, t, scope, context));
            let ty_clr =
                p.ty.as_ref()
                    .map(|t| clr_text(&t.uid, &scope.tps, &scope.mps))
                    .unwrap_or_default();
            let kind = match cp.modifier.as_deref() {
                Some("ref" | "in") => ParamKind::ByRef,
                Some("out") => ParamKind::Out,
                Some("params") => ParamKind::Variadic,
                _ => ParamKind::Positional,
            };
            ParamPart {
                id: param_id(&cp.modifier, &ty_clr),
                in_name: (cp.modifier.as_deref() == Some("in")).then(|| p.id.clone()),
                ext: ParamExt {
                    name: p.id.clone(),
                    modifier: cp.modifier.clone(),
                    this: cp.this,
                    nullable: ty.as_ref().and_then(|t| t.nullable),
                },
                param: Param {
                    name: p.id.clone(),
                    kind,
                    ty,
                    optional: cp.default.is_some(),
                    default: cp.default,
                },
            }
        })
        .collect();
    Callable {
        ids: parts.iter().map(|p| p.id.clone()).collect(),
        in_params: parts.iter().filter_map(|p| p.in_name.clone()).collect(),
        param_ext: parts.iter().map(|p| p.ext.clone()).collect(),
        params: parts.into_iter().map(|p| p.param).collect(),
        matched,
    }
}

/// The member id: `Owner#Name`, with the generic arity, the parameter ids and, for the conversion
/// operators, the return type after `->`.
fn member_id(
    owner: &str,
    name: &str,
    arity: usize,
    ret_clr: &Option<String>,
    sig: &Option<Callable>,
) -> String {
    let ret_suffix = match (name, ret_clr) {
        ("op_Implicit" | "op_Explicit", Some(r)) => format!("->{r}"),
        _ => String::new(),
    };
    let arity_suffix = if arity > 0 {
        format!("``{arity}")
    } else {
        String::new()
    };
    let params_part = match sig {
        Some(cs) => format!("({})", cs.ids.join(",")),
        None => String::new(),
    };
    format!("{owner}#{name}{arity_suffix}{params_part}{ret_suffix}")
}

/// The symbol kind of a member from its DocFX kind and modifiers, or the reason it is unknown.
fn member_kind(m: &Node, mods: &[String], is_enum: bool) -> Result<Kind, String> {
    Ok(match m.kind.as_str() {
        "constructor" => Kind::Constructor,
        "method" | "operator" => Kind::Method,
        "property" => Kind::Property,
        "field" if is_enum => Kind::EnumCase,
        "field" if mods.iter().any(|x| x == "const") => Kind::Constant,
        "field" => Kind::Field,
        "event" => Kind::Event,
        other => return Err(format!("unknown DocFX member kind {other:?}, skipped")),
    })
}

/// The member id needs the arity of the member's own generic parameters, so it is built here.
fn member_visibility(type_vis: Visibility, sealed_or_static: bool, own: Visibility) -> Visibility {
    let vis = if rank(type_vis) < rank(own) {
        type_vis
    } else {
        own
    };
    if vis == Visibility::Protected && sealed_or_static {
        Visibility::Internal
    } else {
        vis
    }
}

/// What one type declaration says about itself, read once and shared by its symbol and members.
struct TypeFacts<'a> {
    /// The uid of the enclosing type, when it is one of the types read.
    parent_type: Option<&'a str>,
    /// The symbol kind of the type.
    kind: Kind,
    /// The modifier keywords of the declaration.
    mods: Vec<String>,
    /// The declaration text after its keywords.
    rest: &'a str,
    /// Whether the declaration is a record.
    is_record: bool,
    /// The type parameters in scope for the type.
    scope: Scope,
    /// The nullable context in force for the type.
    context: Option<u8>,
    /// The access keyword as written, or the C# default.
    raw_vis: String,
    /// Whether the access keyword was missing and the C# default was used.
    vis_defaulted: bool,
    /// The effective visibility of the type.
    tvis: Visibility,
}

/// Reads the facts of one type declaration from its C# text and raw attributes.
fn type_facts<'a>(t: &'a Node, by_uid: &BTreeMap<&str, &Node>) -> TypeFacts<'a> {
    let decl = skip_attrs(content_csharp(&t.syntax));
    let (vis_kw, mods, rest) = leading(decl);
    let parent_type = t.parent.as_deref().filter(|p| by_uid.contains_key(p));
    let kind = match t.kind.as_str() {
        "class" => Kind::Class,
        "struct" => Kind::Struct,
        "interface" => Kind::Interface,
        "enum" => Kind::Enum,
        _ => Kind::Other,
    };
    let context = nullable_context(&t.attributes).or_else(|| {
        parent_type
            .and_then(|p| by_uid.get(p))
            .and_then(|n| nullable_context(&n.attributes))
    });
    let vis_defaulted = vis_kw.is_none();
    let raw_vis = vis_kw.unwrap_or_else(|| {
        if parent_type.is_none() {
            "internal".into()
        } else {
            "private".into()
        }
    });
    let own = vis_of(&raw_vis);
    let tvis = match parent_type {
        Some(pt) => {
            let up = effective_vis(by_uid, Some(pt), 0);
            if rank(up) < rank(own) { up } else { own }
        }
        None => own,
    };
    TypeFacts {
        parent_type,
        kind,
        mods,
        rest,
        is_record: rest.starts_with("record "),
        scope: type_scope(t, by_uid, parent_type),
        context,
        raw_vis,
        vis_defaulted,
        tvis,
    }
}

/// The type parameters in scope for a type: those of its enclosing types, outermost first, then
/// its own.
fn type_scope(t: &Node, by_uid: &BTreeMap<&str, &Node>, parent_type: Option<&str>) -> Scope {
    let chain = ancestors(parent_type, by_uid, 0);
    let inherited = chain
        .iter()
        .rev()
        .filter_map(|pu| by_uid.get(pu.as_str()))
        .flat_map(|n| tparam_names(n.syntax.as_ref()));
    Scope {
        tps: inherited.chain(tparam_names(t.syntax.as_ref())).collect(),
        mps: vec![],
    }
}

/// The chain of enclosing types from `p` outwards, stopping after 33 levels.
fn ancestors(p: Option<&str>, by_uid: &BTreeMap<&str, &Node>, depth: usize) -> Vec<String> {
    match p {
        Some(pu) if depth <= 32 => {
            let up = by_uid
                .get(pu)
                .and_then(|n| n.parent.as_deref())
                .filter(|x| by_uid.contains_key(x));
            std::iter::once(pu.to_string())
                .chain(ancestors(up, by_uid, depth + 1))
                .collect()
        }
        _ => vec![],
    }
}

/// The effective visibility of a type: its own, capped by every enclosing type's.
fn effective_vis(by_uid: &BTreeMap<&str, &Node>, uid: Option<&str>, depth: usize) -> Visibility {
    let Some(n) = uid.and_then(|u| by_uid.get(u)) else {
        return Visibility::Public;
    };
    let parent = n.parent.as_deref().filter(|p| by_uid.contains_key(p));
    let (vis, _, _) = leading(skip_attrs(content_csharp(&n.syntax)));
    let own = match vis {
        Some(v) => vis_of(&v),
        None if parent.is_none() => Visibility::Internal,
        None => Visibility::Private,
    };
    if depth >= 32 || parent.is_none() {
        return own;
    }
    let up = effective_vis(by_uid, parent, depth + 1);
    if rank(up) < rank(own) { up } else { own }
}

/// A supertype relation to a type named by its CLR text.
fn supertype(relation: &str, ctx: &Ctx<'_>, text: &str, scope: &Scope) -> Supertype {
    Supertype {
        relation: relation.into(),
        ty: ctx.parse(&clr_text(text, &scope.tps, &scope.mps), &scope.names()),
    }
}

/// The symbols of one type declaration: the type first, then its members. A delegate has only its
/// `Invoke` signature, so it is one symbol.
fn type_entries(
    t: &Node,
    ctx: &Ctx<'_>,
    by_uid: &BTreeMap<&str, &Node>,
) -> (Vec<Symbol>, Vec<Unresolved>) {
    let facts = type_facts(t, by_uid);
    let s = type_symbol(t, ctx, &facts);
    if t.kind == "delegate" {
        return (vec![attach_invoke(s, t, ctx, &facts)], vec![]);
    }
    let (members, unresolved) = type_members(t, ctx, &facts);
    (std::iter::once(s).chain(members).collect(), unresolved)
}

/// The symbol of a type: its id, kind, visibility, type parameters, supertypes, annotations and
/// extension facts.
fn type_symbol(t: &Node, ctx: &Ctx<'_>, facts: &TypeFacts<'_>) -> Symbol {
    let kind = facts.kind;
    let scope = &facts.scope;
    let base = t
        .inheritance
        .iter()
        .map(String::as_str)
        .rfind(|b| !matches!(*b, "System.Object" | "System.ValueType" | "System.Enum"));
    let interfaces: &[String] = if kind == Kind::Enum {
        &[]
    } else {
        &t.implements
    };
    let relation = if kind == Kind::Interface {
        "extends"
    } else {
        "implements"
    };
    let supertypes: Vec<Supertype> = base
        .into_iter()
        .map(|b| supertype("extends", ctx, b, scope))
        .chain(
            interfaces
                .iter()
                .map(|i| supertype(relation, ctx, i, scope)),
        )
        .collect();
    let base_type = t
        .inheritance
        .iter()
        .map(String::as_str)
        .rfind(|b| *b != "System.Object");
    let ext = ext::map([
        ext::opt("namespace", t.namespace.as_deref()),
        ext::when(
            facts.raw_vis != "public",
            "accessibility",
            facts.raw_vis.clone(),
        ),
        ext::when(facts.vis_defaulted, "default_visibility", true),
        ext::always("kind", t.kind.clone()),
        ext::always("visibility", facts.raw_vis.clone()),
        ext::when(facts.is_record, "record", true),
        ext::opt("baseType", base_type),
        ext::when(!t.implements.is_empty(), "interfaces", t.implements.clone()),
        ext::when(
            kind == Kind::Enum,
            "underlying_type",
            enum_underlying(facts.rest),
        ),
        ext::when(
            kind == Kind::Enum && t.attributes.iter().any(|a| a.ty == "System.FlagsAttribute"),
            "flags",
            true,
        ),
        ext::when(t.kind == "delegate", "delegate", true),
        ext::when(
            kind != Kind::Enum && !t.implements.is_empty(),
            "interfaces_flattened",
            true,
        ),
    ]);
    Symbol {
        parent: facts.parent_type.map(str::to_string),
        visibility: facts.tvis,
        modifiers: facts.mods.clone(),
        type_params: type_params(
            ctx,
            t.syntax.as_ref(),
            facts.rest,
            scope,
            &type_variance(facts.rest),
        ),
        supertypes,
        deprecated: deprecation(&t.attributes),
        internal: hidden_from_editor(&t.attributes),
        docs: t.summary.clone().filter(|d| !d.is_empty()),
        annotations: annotations(&t.attributes),
        ext,
        ..Symbol::new(t.uid.clone(), kind, strip_arity(&t.uid, facts.parent_type))
    }
}

/// Sets the signature of a delegate's symbol from its `Invoke` member, when the node has one.
fn attach_invoke(s: Symbol, t: &Node, ctx: &Ctx<'_>, facts: &TypeFacts<'_>) -> Symbol {
    let Some(inv) = t
        .children
        .iter()
        .find(|m| member_name(&m.uid, &t.uid) == "Invoke")
    else {
        return s;
    };
    let call = callable(ctx, inv, &facts.scope, facts.context);
    let returns = inv
        .syntax
        .as_ref()
        .and_then(|sy| sy.ret.as_ref())
        .and_then(|r| r.ty.as_ref())
        .filter(|r| r.uid != "System.Void")
        .map(|r| type_ref(ctx, r, &facts.scope, facts.context));
    Symbol {
        signature: Some(Signature {
            params: call.params,
            returns,
            throws: vec![],
        }),
        ..s
    }
}

/// Where a member sits: its owning type node, the type's scope and its visibility and kind.
struct MemberSite<'a> {
    /// The owning type node.
    owner: &'a Node,
    /// The type parameters in scope for the owner.
    scope: &'a Scope,
    /// The nullable context of the owner.
    context: Option<u8>,
    /// The effective visibility of the owner.
    type_vis: Visibility,
    /// Whether the owner is sealed or static, or a struct.
    sealed_or_static: bool,
    /// The symbol kind of the owner.
    type_kind: Kind,
}

/// The symbols of the members of one type, and the problems found with them. Compiler-generated
/// and template members are skipped; enum cases are numbered.
fn type_members(t: &Node, ctx: &Ctx<'_>, facts: &TypeFacts<'_>) -> (Vec<Symbol>, Vec<Unresolved>) {
    let sealed_or_static =
        facts.mods.iter().any(|m| m == "sealed" || m == "static") || facts.kind == Kind::Struct;
    let site = MemberSite {
        owner: t,
        scope: &facts.scope,
        context: facts.context,
        type_vis: facts.tvis,
        sealed_or_static,
        type_kind: facts.kind,
    };
    let (symbols, unresolved): (Vec<Option<Symbol>>, Vec<Vec<Unresolved>>) = t
        .children
        .iter()
        .filter(|m| {
            let name = member_name(&m.uid, &t.uid);
            !(name.contains('<') || name.contains('$') || name == ".cctor")
        })
        .map(|m| member_symbol(ctx, &site, m))
        .unzip();
    let members: Vec<Symbol> = symbols.into_iter().flatten().collect();
    let members = if facts.kind != Kind::Enum {
        members
    } else if t.values_unrendered {
        members
            .into_iter()
            .map(|m| {
                if m.kind == Kind::EnumCase {
                    Symbol {
                        ext: ext::with(m.ext, "value_unrendered", true),
                        ..m
                    }
                } else {
                    m
                }
            })
            .collect()
    } else {
        number_enum_cases(members)
    };
    (members, unresolved.concat())
}

/// Gives enum members without an explicit value the value C# would give them: the previous value
/// plus one, starting from zero.
fn number_enum_cases(members: Vec<Symbol>) -> Vec<Symbol> {
    members
        .into_iter()
        .fold((vec![], Some(0_i64)), |(out, next), m| {
            if m.kind != Kind::EnumCase {
                return (appended(out, m), next);
            }
            match m.value.as_deref().map(str::parse::<i64>) {
                Some(Ok(v)) => (appended(out, m), Some(v + 1)),
                Some(Err(_)) => (appended(out, m), None),
                None => {
                    let value = next.map(|v| v.to_string());
                    let m = Symbol {
                        value,
                        ext: ext::with(m.ext, "implicit_value", true),
                        ..m
                    };
                    (appended(out, m), next.map(|v| v + 1))
                }
            }
        })
        .0
}

/// The list with `item` added at the end.
fn appended<T>(list: Vec<T>, item: T) -> Vec<T> {
    list.into_iter().chain(std::iter::once(item)).collect()
}

/// The symbol of one member, or none when its kind is not known, with the problems found.
fn member_symbol(
    c: &Ctx<'_>,
    site: &MemberSite<'_>,
    m: &Node,
) -> (Option<Symbol>, Vec<Unresolved>) {
    let owner = site.owner.uid.as_str();
    let name = member_name(&m.uid, owner);
    let (vis_kw, mods, rest) = leading(skip_attrs(content_csharp(&m.syntax)));
    let member_ctx = nullable_context(&m.attributes).or(site.context);
    let kind = match member_kind(m, &mods, site.type_kind == Kind::Enum) {
        Ok(kind) => kind,
        Err(reason) => {
            return (
                None,
                vec![Unresolved {
                    symbol: Some(m.uid.clone()),
                    reason,
                }],
            );
        }
    };
    let mscope = Scope {
        mps: tparam_names(m.syntax.as_ref()),
        ..site.scope.clone()
    };

    let vis_defaulted = vis_kw.is_none();
    let raw_vis = vis_kw.unwrap_or_else(|| {
        if matches!(site.type_kind, Kind::Enum | Kind::Interface) {
            "public".into()
        } else {
            "private".into()
        }
    });
    let vis = member_visibility(site.type_vis, site.sealed_or_static, vis_of(&raw_vis));

    let callable_kind = matches!(kind, Kind::Constructor | Kind::Method);
    let indexer = m.kind == "property" && rest.contains("this[");
    let has_params = m.syntax.as_ref().is_some_and(|s| !s.parameters.is_empty());
    let sig = (callable_kind || indexer || has_params).then(|| callable(c, m, &mscope, member_ctx));

    let ret_uid = m
        .syntax
        .as_ref()
        .and_then(|s| s.ret.as_ref())
        .and_then(|r| r.ty.as_ref());
    let ret_clr = ret_uid.map(|t| clr_text(&t.uid, &mscope.tps, &mscope.mps));
    let mid = member_id(owner, &name, mscope.mps.len(), &ret_clr, &sig);
    let returns = ret_uid.map(|r| type_ref(c, r, &mscope, member_ctx));
    let void = ret_uid.is_none_or(|r| r.uid == "System.Void");

    let unresolved: Vec<Unresolved> = sig
        .as_ref()
        .filter(|cs| !cs.matched)
        .map(|_| Unresolved {
            symbol: Some(mid.clone()),
            reason: "C# parameter list does not match the DocFX parameters; modifiers and \
                     defaults not applied"
                .into(),
        })
        .into_iter()
        .collect();

    let (param_ext, in_params): (&[ParamExt], &[String]) = sig
        .as_ref()
        .map_or((&[], &[]), |cs| (&cs.param_ext, &cs.in_params));
    let accessor_facts = if m.kind == "property" {
        accessor_facts(rest, &raw_vis)
    } else {
        vec![]
    };
    let ext = ext::map(
        [
            ext::when(m.is_extension_method, "extension", true),
            ext::when(m.kind == "operator", "operator", true),
            ext::when(raw_vis != "public", "accessibility", raw_vis.clone()),
            ext::when(vis_defaulted, "default_visibility", true),
            ext::always("kind", m.kind.clone()),
            ext::always("id", m.uid.clone()),
            ext::always("visibility", raw_vis.clone()),
            ext::when(
                m.attributes
                    .iter()
                    .any(|a| a.ty.ends_with("CompilerGeneratedAttribute")),
                "compiler_generated",
                true,
            ),
            ext::when(mods.iter().any(|x| x == "async"), "async", true),
            returns
                .as_ref()
                .and_then(|r| ext::always("returnNullable", r.nullable)),
            ext::when(
                !param_ext.is_empty(),
                "parameters",
                ext::parameters(param_ext),
            ),
            ext::when(!in_params.is_empty(), "in_params", in_params.to_vec()),
        ]
        .into_iter()
        .chain(accessor_facts),
    );

    let (signature, ty) = match kind {
        Kind::Constructor | Kind::Method => (
            sig.map(|cs| signature_of(cs, if void { None } else { returns.clone() })),
            None,
        ),
        Kind::Property if indexer => (
            sig.map(|cs| signature_of(cs, returns.clone())),
            returns.clone(),
        ),
        Kind::Property | Kind::Field | Kind::Constant | Kind::Event => (None, returns.clone()),
        _ => (None, None),
    };
    let value = if matches!(kind, Kind::Constant | Kind::EnumCase) {
        top_level_eq(rest).map(|e| rest[e + 1..].trim().to_string())
    } else {
        None
    };
    let symbol = Symbol {
        parent: Some(owner.to_string()),
        visibility: vis,
        modifiers: mods
            .iter()
            .filter(|x| x.as_str() != "async")
            .cloned()
            .collect(),
        type_params: type_params(c, m.syntax.as_ref(), rest, &mscope, &[]),
        signature,
        ty,
        value,
        deprecated: deprecation(&m.attributes),
        internal: hidden_from_editor(&m.attributes),
        docs: m.summary.clone().filter(|d| !d.is_empty()),
        annotations: annotations(&m.attributes),
        ext,
        ..Symbol::new(mid, kind, name)
    };
    (Some(symbol), unresolved)
}

/// The facts of a property's accessors: the getter and setter visibility, and whether the setter
/// is `init`.
fn accessor_facts(rest: &str, prop_vis: &str) -> Vec<Fact> {
    let (getter, setter, init) = accessors(rest, prop_vis);
    vec![
        ext::always("getter", getter),
        ext::always("setter", setter),
        ext::when(init, "init_only", true),
    ]
}

/// The signature of a callable: its parameters and its return type.
fn signature_of(cs: Callable, returns: Option<TypeRef>) -> Signature {
    Signature {
        params: cs.params,
        returns,
        throws: vec![],
    }
}

/// The type parameters of a declaration with their bounds and variance.
fn type_params(
    c: &Ctx<'_>,
    syntax: Option<&Syntax>,
    rest: &str,
    scope: &Scope,
    variance: &[Option<String>],
) -> Vec<TypeParam> {
    let Some(sy) = syntax else {
        return vec![];
    };
    let clauses = where_clauses(rest);
    sy.type_params
        .iter()
        .enumerate()
        .map(|(i, tp)| {
            let bounds = clauses
                .iter()
                .find(|(n, _)| n == &tp.id)
                .map(|(_, bs)| bs.iter().map(|b| bound(c, b, scope)).collect())
                .unwrap_or_default();
            TypeParam {
                name: tp.id.clone(),
                bounds,
                variance: variance.get(i).cloned().flatten(),
                default: None,
            }
        })
        .collect()
}

/// One constraint on a type parameter; the special constraints are builtins.
fn bound(c: &Ctx<'_>, b: &str, scope: &Scope) -> TypeRef {
    let t = c.parse(b, &scope.names());
    if matches!(
        b,
        "class" | "struct" | "new()" | "notnull" | "unmanaged" | "default"
    ) {
        TypeRef {
            origin: Origin::Builtin,
            ..t
        }
    } else {
        t
    }
}

/// The nullable context of a node, from its `NullableContext` attribute.
fn nullable_context(attrs: &[RawAttr]) -> Option<u8> {
    attrs
        .iter()
        .find(|a| a.ty.ends_with("NullableContextAttribute"))
        .and_then(|a| a.arguments.first())
        .and_then(|a| a.value.parse().ok())
}

/// One attribute as an annotation: its type, with its arguments when it has any.
fn annotation(a: &RawAttr) -> String {
    let args: Vec<String> = a.arguments.iter().map(|x| x.value.clone()).collect();
    if args.is_empty() {
        a.ty.clone()
    } else {
        format!("{}({})", a.ty, args.join(", "))
    }
}

/// Whether an attribute is compiler-only noise that the annotations leave out.
fn is_compiler_noise(a: &RawAttr) -> bool {
    a.ty.starts_with("System.Runtime.CompilerServices.")
        && (a.ty.ends_with("NullableAttribute")
            || a.ty.ends_with("NullableContextAttribute")
            || a.ty.ends_with("CompilerGeneratedAttribute"))
}

/// The annotations of a declaration: its attributes, without the compiler-only ones.
fn annotations(attrs: &[RawAttr]) -> Vec<String> {
    attrs
        .iter()
        .filter(|a| !is_compiler_noise(a))
        .map(annotation)
        .collect()
}

/// The deprecation of a declaration from its `Obsolete` attribute.
fn deprecation(attrs: &[RawAttr]) -> Option<Deprecation> {
    let a = attrs.iter().find(|a| a.ty.ends_with("ObsoleteAttribute"))?;
    let message = a
        .arguments
        .first()
        .map(|x| x.value.clone())
        .filter(|m| !m.is_empty());
    let for_removal = a
        .arguments
        .get(1)
        .is_some_and(|x| x.value.eq_ignore_ascii_case("true"));
    Some(Deprecation {
        message,
        since: None,
        for_removal,
    })
}

/// Whether an `EditorBrowsable(Never)` attribute hides a declaration from editors.
fn hidden_from_editor(attrs: &[RawAttr]) -> bool {
    attrs.iter().any(|a| {
        a.ty.ends_with("EditorBrowsableAttribute")
            && a.arguments
                .first()
                .is_some_and(|x| matches!(x.value.as_str(), "1" | "Never"))
    })
}

/// The raw nodes of the type items, each nested under the type that encloses it, with the
/// problems found with their members.
pub(crate) fn type_nodes(items: &[Item]) -> (Vec<Node>, Vec<Unresolved>) {
    let uids: Vec<&str> = items.iter().map(|p| p.path.as_str()).collect();
    let (nodes, unresolved): (Vec<Node>, Vec<Vec<Unresolved>>) = items
        .iter()
        .map(|p| type_node(p, enclosing(&p.path, &uids)))
        .unzip();
    (nodes, unresolved.concat())
}

/// The longest uid that the path is nested under, separated by a dot.
fn enclosing(path: &str, uids: &[&str]) -> Option<String> {
    uids.iter()
        .copied()
        .filter(|u| {
            path.len() > u.len() && path.starts_with(*u) && path[u.len()..].starts_with('.')
        })
        .max_by_key(|u| u.len())
        .map(str::to_string)
}

/// The raw node of one type item, with its members or its delegate invoke nested in it.
fn type_node(p: &Item, parent: Option<String>) -> (Node, Vec<Unresolved>) {
    let (children, unresolved): (Vec<Node>, Vec<Unresolved>) = if p.kind == "delegate" {
        (
            delegate_invoke(&p.sig.decl, &p.path)
                .map(|d| delegate_node(&d, p))
                .into_iter()
                .collect(),
            vec![],
        )
    } else {
        member_nodes(p)
    };
    let node = Node {
        uid: p.path.clone(),
        kind: p.kind.into(),
        parent,
        namespace: non_empty(&p.sig.namespace),
        syntax: Some(Syntax {
            content: vec![Lang::csharp(&p.sig.decl)],
            parameters: vec![],
            ret: None,
            type_params: tp_ids(&p.sig.tparams),
        }),
        children,
        attributes: leading_attrs(&p.sig.decl),
        inheritance: p.bases.clone(),
        implements: p.sig.implements.clone(),
        assemblies: non_empty(&p.sig.assembly).into_iter().collect(),
        summary: non_empty(p.docs.as_deref().unwrap_or("")),
        values_unrendered: p.kind == "enum",
        ..Default::default()
    };
    (node, unresolved)
}

/// The raw nodes of the members of a type, in page order. A section with no kind is skipped and
/// reported.
fn member_nodes(p: &Item) -> (Vec<Node>, Vec<Unresolved>) {
    let (children, unresolved): (Vec<Option<Node>>, Vec<Option<Unresolved>>) = p
        .members
        .iter()
        .map(|m| {
            if m.kind.is_empty() {
                return (
                    None,
                    Some(Unresolved {
                        symbol: m.sig.uid.clone(),
                        reason: "DocFX HTML section not read, member skipped".into(),
                    }),
                );
            }
            let node = match &m.sig.uid {
                Some(uid) => member_node(p, m, uid),
                None => case_row(p, m),
            };
            (Some(node), None)
        })
        .unzip();
    (
        children.into_iter().flatten().collect(),
        unresolved.into_iter().flatten().collect(),
    )
}

/// The raw node of a member under a heading with a uid, read from its declaration.
fn member_node(owner: &Item, member: &Item, uid: &str) -> Node {
    let decl = member.sig.decl.as_str();
    let scope: Vec<String> = owner
        .sig
        .tparams
        .iter()
        .chain(&member.sig.tparams)
        .cloned()
        .collect();
    let (_, _, rest) = leading(skip_attrs(decl));
    let sig = DeclSig::member(uid, member.kind, rest, &owner.sig.links, &scope);
    Node {
        uid: uid.into(),
        kind: member.kind.into(),
        parent: Some(owner.path.clone()),
        syntax: Some(Syntax {
            content: vec![Lang::csharp(decl)],
            parameters: raw_params(&sig),
            ret: raw_return(&sig),
            type_params: tp_ids(&member.sig.tparams),
        }),
        attributes: leading_attrs(decl),
        summary: non_empty(member.docs.as_deref().unwrap_or("")),
        is_extension_method: sig.is_extension(),
        ..Default::default()
    }
}

/// The raw node of an enum case row: a field named by its declaration text, with no uid of its
/// own.
fn case_row(owner: &Item, m: &Item) -> Node {
    Node {
        uid: format!("{}.{}", owner.path, m.sig.decl),
        kind: "field".into(),
        parent: Some(owner.path.clone()),
        syntax: Some(Syntax {
            content: vec![Lang::csharp(&m.sig.decl)],
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// The raw node of a delegate's `Invoke`, a method of the delegate's page.
fn delegate_node(d: &DelegateDecl, owner: &Item) -> Node {
    let scope = owner.sig.tparams.as_slice();
    let (_, _, rest) = leading(&d.content);
    let returns = (!d.ret.is_empty() && d.ret != "void")
        .then(|| Typed::read(d.ret.clone(), &owner.sig.links, scope));
    let sig = DeclSig {
        params: doc_params(&d.uid, "method", rest, &owner.sig.links, scope),
        returns,
    };
    Node {
        uid: d.uid.clone(),
        kind: "method".into(),
        parent: Some(owner.path.clone()),
        syntax: Some(Syntax {
            content: vec![Lang::csharp(&d.content)],
            parameters: raw_params(&sig),
            ret: raw_return(&sig),
            type_params: vec![],
        }),
        is_extension_method: sig.is_extension(),
        ..Default::default()
    }
}

/// The raw parameters of a signature, with each type's uid and displayed text.
fn raw_params(sig: &DeclSig) -> Vec<RawParam> {
    sig.params.iter().map(raw_param).collect()
}

/// One raw parameter of a signature.
fn raw_param(p: &DocParam) -> RawParam {
    RawParam {
        id: p.name.clone(),
        ty: Some(type_obj(&p.ty)),
    }
}

/// The raw return of a signature, when the member returns a type.
fn raw_return(sig: &DeclSig) -> Option<RawReturn> {
    sig.returns.as_ref().map(|t| RawReturn {
        ty: Some(type_obj(t)),
    })
}

/// The raw type object of a displayed type.
fn type_obj(t: &Typed) -> TypeObj {
    TypeObj {
        uid: t.uid.clone(),
        full_name: vec![Lang::csharp(&t.text)],
    }
}

/// The type parameter references of a list of names.
fn tp_ids(names: &[String]) -> Vec<TpId> {
    names.iter().map(|t| TpId { id: t.clone() }).collect()
}

/// The text when it is not empty; the model keeps no summary for empty docs.
fn non_empty(s: &str) -> Option<String> {
    (!s.is_empty()).then(|| s.to_string())
}

/// Builds the snapshot from the raw type nodes. `source` is the tool and the format version;
/// `html` marks every symbol with `ext.source`.
pub(crate) fn snapshot(
    types: Vec<Node>,
    unresolved: Vec<Unresolved>,
    source: (&str, &str),
    html: bool,
) -> Snapshot {
    let package = types
        .iter()
        .find_map(|t| t.assemblies.first().cloned())
        .unwrap_or_default();
    let by_uid: BTreeMap<&str, &Node> = types.iter().map(|t| (t.uid.as_str(), t)).collect();
    let ctx = Ctx {
        assembly: &package,
        known: by_uid.keys().copied().collect(),
        kinds: types
            .iter()
            .map(|t| (t.uid.as_str(), t.kind.as_str()))
            .collect(),
    };

    let (per_type, per_type_unresolved): (Vec<Vec<Symbol>>, Vec<Vec<Unresolved>>) =
        types.iter().map(|t| type_entries(t, &ctx, &by_uid)).unzip();
    let symbols: Vec<Symbol> = per_type.into_iter().flatten().collect();
    let sorted = stable_sorted(symbols.into_iter().map(|s| (s.id.clone(), s)).collect());
    let first: BTreeMap<String, usize> = sorted
        .iter()
        .enumerate()
        .rev()
        .map(|(i, s)| (s.id.clone(), i))
        .collect();
    let (kept, dropped): (Vec<(usize, Symbol)>, Vec<(usize, Symbol)>) = sorted
        .into_iter()
        .enumerate()
        .partition(|(i, s)| first[&s.id] == *i);
    let duplicates = dropped.iter().map(|(_, s)| Unresolved {
        symbol: Some(s.id.clone()),
        reason: "duplicate symbol id, later occurrence dropped".into(),
    });
    let unique: Vec<Symbol> = kept
        .into_iter()
        .map(|(_, s)| {
            if html {
                Symbol {
                    ext: ext::with(s.ext, "source", "html"),
                    ..s
                }
            } else {
                s
            }
        })
        .collect();

    let all_unresolved: Vec<Unresolved> = unresolved
        .into_iter()
        .chain(per_type_unresolved.into_iter().flatten())
        .chain(duplicates)
        .collect();
    let sorted_unresolved = stable_sorted(
        all_unresolved
            .into_iter()
            .map(|u| ((u.symbol.clone(), u.reason.clone()), u))
            .collect(),
    );

    Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "dotnet".into(),
        package,
        source: SourceInfo {
            tool: source.0.into(),
            tool_version: None,
            format_version: Some(source.1.into()),
        },
        symbols: unique,
        unresolved: sorted_unresolved,
    }
}

/// The values of a list in key order, with equal keys kept in their original order.
fn stable_sorted<K: Ord, V>(keyed: Vec<(K, V)>) -> Vec<V> {
    keyed
        .into_iter()
        .enumerate()
        .map(|(i, (k, v))| ((k, i), v))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect()
}
