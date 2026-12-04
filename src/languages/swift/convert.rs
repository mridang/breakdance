//! Builds the snapshot from the symbol graphs of the input: the live symbols, their ids and
//! parents, their symbol records, and the relationships and raw records attached to them.
//!
//! Decisions:
//! - A symbol is live once per USR, and a synthesized symbol (a USR with `::SYNTHESIZED::`) is
//!   set aside and counted in one unresolved entry.
//! - Ids are the dotted name a symbol takes, with a suffix only when two symbols would share it:
//!   the parameter types and static-ness tell them apart, and a number does when those do not.
//! - A relationship counts once per (kind, source, target), and the first copy is the one read.
//! - Supertypes are sorted by relation and text, and duplicates of the same pair are dropped.

use super::ext::{self, Ext, Value};
use super::model::{Availability, GConstraint, Graph, Meta, Rel, Sym};
use super::signature::{
    Tail, classify, demangle, enum_value, failable, find_top, frag_text, intro_index, lookup,
    make_type, norm, parse_callable, parse_callable_full, property_type,
};
use crate::model::{
    Deprecation, Kind, Origin, Param, SCHEMA_VERSION, Signature, Snapshot, SourceInfo, Supertype,
    Symbol, TypeParam, TypeRef, Unresolved, Visibility,
};
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

/// The live symbols of the graphs, with the synthesized ones set aside.
struct Live {
    /// Each live symbol with the module of the graph it came from. A repeated USR keeps its first
    /// copy.
    by_usr: BTreeMap<String, (Sym, String)>,
    /// The USRs of the synthesized symbols that were skipped.
    synth_usrs: BTreeSet<String>,
}

/// The parent of each member and the protocol requirement kind of each requirement.
struct Links {
    /// The USR of the parent of each symbol whose parent is in the input.
    parent_usr: BTreeMap<String, String>,
    /// `required` or `optional` for each protocol requirement.
    req_kind: BTreeMap<String, &'static str>,
}

/// What the relationships of the graphs attach to symbols, and what they leave unresolved.
struct Attached {
    /// The supertype each conformance or inheritance adds to its source symbol, in order.
    supers: Vec<(String, Supertype)>,
    /// The extension entries relationships set on their source symbol. A later entry for the
    /// same key wins.
    ext: BTreeMap<(String, String), Value>,
    /// The relationships that could not be attached.
    unresolved: Vec<Unresolved>,
}

/// One effect a relationship has on the symbols.
enum Effect {
    /// A relationship that could not be attached.
    Unresolved(Unresolved),
    /// A supertype added to the source symbol.
    Supertype(String, Supertype),
    /// An extension entry set on the source symbol.
    Ext(String, String, Value),
}

/// One record the graphs keep as written, with the shared record of its kind.
enum RawItem {
    /// A synthesized symbol record, kept on the snapshot.
    Synthesized(Value),
    /// A relationship record, with the USR it starts from.
    Relation(String, Value),
}

/// The raw records the graphs keep, grouped by where they go.
struct Raw {
    /// Each attached relationship record with the id of the symbol it goes on.
    attached: Vec<(String, Value)>,
    /// The relationship records whose source is not a symbol of the snapshot.
    loose: Vec<Value>,
    /// The synthesized symbol records.
    synthesized: Vec<Value>,
}

/// Builds the snapshot of a package from its graphs, the module graph first.
///
/// Symbols are deduplicated by USR across graphs, and synthesized symbols are skipped with one
/// unresolved entry that counts them. The result is sorted so that the same input always gives the
/// same snapshot.
pub(crate) fn build(graphs: &[Graph]) -> Snapshot {
    let package = graphs[0].module.name.clone();
    let own: BTreeSet<String> = graphs.iter().map(|g| g.module.name.clone()).collect();
    let (format_version, generator) = header(graphs);
    let live = collect(graphs);
    let links = links(graphs, &live);
    let ids = assign(&live, &links.parent_usr);
    let (built, built_unresolved) = build_all(&live, &links, &ids, &own);
    let attached = attach_relations(graphs, &live, &ids, &own);
    let raw = raw_records(graphs, &ids, &live.synth_usrs);
    let unresolved_skipped = (!live.synth_usrs.is_empty()).then(|| Unresolved {
        symbol: None,
        reason: format!(
            "skipped {} synthesized symbols (::SYNTHESIZED:: USRs)",
            live.synth_usrs.len()
        ),
    });
    let unresolved = unresolved_skipped
        .into_iter()
        .chain(built_unresolved)
        .chain(attached.unresolved.iter().map(clone_unresolved))
        .map(|u| ((u.symbol.clone(), u.reason.clone()), u))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect();
    let symbols = finish_symbols(built, &attached, &raw, graphs);
    Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "swift".into(),
        package,
        source: SourceInfo {
            tool: "swift-symbolgraph-extract".into(),
            tool_version: generator,
            format_version,
        },
        symbols: symbols.into_values().collect(),
        unresolved,
    }
}

/// The first format version and the first generator any graph reports.
fn header(graphs: &[Graph]) -> (Option<String>, Option<String>) {
    let metas: Vec<&Meta> = graphs.iter().filter_map(|g| g.metadata.as_ref()).collect();
    let format_version = metas.iter().find_map(|m| {
        m.format_version
            .map(|v| format!("{}.{}.{}", v.major, v.minor, v.patch))
    });
    let generator = metas.iter().find_map(|m| m.generator.clone());
    (format_version, generator)
}

/// A copy of an unresolved entry.
fn clone_unresolved(u: &Unresolved) -> Unresolved {
    Unresolved {
        symbol: u.symbol.clone(),
        reason: u.reason.clone(),
    }
}

/// Keeps the first item for each key, in order.
fn first_of<T, K: Ord>(items: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
    let firsts: BTreeSet<usize> = items
        .iter()
        .enumerate()
        .map(|(i, t)| (key(t), i))
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect();
    items
        .into_iter()
        .enumerate()
        .filter(|(i, _)| firsts.contains(i))
        .map(|(_, t)| t)
        .collect()
}

/// Files each value under its key, keeping the order the values came in.
fn file<V>(items: Vec<(String, V)>) -> BTreeMap<(String, usize), V> {
    items
        .into_iter()
        .enumerate()
        .map(|(i, (key, v))| ((key, i), v))
        .collect()
}

/// The values filed under one key, in the order they were filed.
fn filed<V: Clone>(files: &BTreeMap<(String, usize), V>, key: &str) -> Vec<V> {
    files
        .range((key.to_string(), 0)..=(key.to_string(), usize::MAX))
        .map(|(_, v)| v.clone())
        .collect()
}

/// Collects the live symbols of every graph and sets the synthesized ones aside.
///
/// A symbol whose USR contains `::SYNTHESIZED::` is skipped, because it is standard-library or
/// superclass noise that the package does not declare. Each live symbol records the generic
/// parameters of its enclosing types, so that a member's `T` is recognised as a generic parameter
/// and not as a named type.
fn collect(graphs: &[Graph]) -> Live {
    let all: Vec<(&Sym, &String)> = graphs
        .iter()
        .flat_map(|g| g.symbols.iter().map(move |s| (s, &g.module.name)))
        .collect();
    let synth_usrs: BTreeSet<String> = all
        .iter()
        .map(|(s, _)| s.identifier.precise.as_str())
        .filter(|usr| usr.contains("::SYNTHESIZED::"))
        .map(str::to_string)
        .collect();
    let by_usr: BTreeMap<String, (Sym, String)> = all
        .iter()
        .filter(|(s, _)| !s.identifier.precise.contains("::SYNTHESIZED::"))
        .map(|(s, module)| {
            (
                s.identifier.precise.clone(),
                ((**s).clone(), (**module).clone()),
            )
        })
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    Live {
        by_usr: attach_outer_tparams(graphs, by_usr),
        synth_usrs,
    }
}

/// Each symbol with the generic parameters of its enclosing types, nearest first.
fn attach_outer_tparams(
    graphs: &[Graph],
    by_usr: BTreeMap<String, (Sym, String)>,
) -> BTreeMap<String, (Sym, String)> {
    let member_of: BTreeMap<String, String> = graphs
        .iter()
        .flat_map(|g| g.relationships.iter())
        .filter(|r| r.kind == "memberOf")
        .map(|r| (r.source.clone(), r.target.clone()))
        .collect();
    by_usr
        .iter()
        .map(|(usr, (s, module))| {
            let outer = enclosing_tparams(usr, &member_of, &by_usr);
            (
                usr.clone(),
                (
                    Sym {
                        outer_tparams: outer,
                        ..s.clone()
                    },
                    module.clone(),
                ),
            )
        })
        .collect()
}

/// The generic parameter names of every enclosing type of a symbol, nearest first. The walk stops
/// after 64 levels, which is deeper than any real nesting.
fn enclosing_tparams(
    usr: &str,
    member_of: &BTreeMap<String, String>,
    by_usr: &BTreeMap<String, (Sym, String)>,
) -> Vec<String> {
    let walked = (0..64).try_fold(
        (member_of.get(usr).cloned(), Vec::<String>::new()),
        |(cur, names), _| match cur {
            None => std::ops::ControlFlow::Break(names),
            Some(u) => {
                let more = by_usr
                    .get(&u)
                    .map(|(s, _)| generic_names(s))
                    .unwrap_or_default();
                std::ops::ControlFlow::Continue((
                    member_of.get(&u).cloned(),
                    names.into_iter().chain(more).collect(),
                ))
            }
        },
    );
    match walked {
        std::ops::ControlFlow::Break(names) => names,
        std::ops::ControlFlow::Continue((_, names)) => names,
    }
}

/// The names of the generic parameters a symbol declares.
fn generic_names(s: &Sym) -> Vec<String> {
    s.generics
        .iter()
        .flat_map(|g| g.parameters.iter().map(|p| p.name.clone()))
        .collect()
}

/// The relationships of the graphs that touch no synthesized symbol, each kind once per pair.
fn kept_relations<'a>(graphs: &'a [Graph], live: &Live) -> Vec<&'a Rel> {
    first_of(
        graphs
            .iter()
            .flat_map(|g| g.relationships.iter())
            .filter(|r| {
                !live.synth_usrs.contains(&r.source) && !live.synth_usrs.contains(&r.target)
            })
            .collect(),
        |r| (r.kind.clone(), r.source.clone(), r.target.clone()),
    )
}

/// The parent of each member whose parent is a live symbol, and the requirement kind of each
/// protocol member.
fn links(graphs: &[Graph], live: &Live) -> Links {
    let kept = kept_relations(graphs, live);
    Links {
        parent_usr: kept
            .iter()
            .filter(|r| {
                matches!(
                    r.kind.as_str(),
                    "memberOf" | "requirementOf" | "optionalRequirementOf"
                )
            })
            .filter(|r| live.by_usr.contains_key(&r.source) && live.by_usr.contains_key(&r.target))
            .map(|r| (r.source.clone(), r.target.clone()))
            .collect(),
        req_kind: kept
            .iter()
            .filter_map(|r| match r.kind.as_str() {
                "requirementOf" => Some((r.source.clone(), "required")),
                "optionalRequirementOf" => Some((r.source.clone(), "optional")),
                _ => None,
            })
            .collect(),
    }
}

/// Assigns every live symbol its id, shallow symbols first so that children build on parent ids.
fn assign(live: &Live, parent_usr: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let by_usr = &live.by_usr;
    let order: Vec<&String> = by_usr
        .iter()
        .map(|(usr, (s, _))| ((s.path.len(), usr), usr))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect();
    let depths: BTreeSet<usize> = by_usr.values().map(|(s, _)| s.path.len()).collect();
    depths
        .into_iter()
        .fold(BTreeMap::new(), |ids: BTreeMap<String, String>, depth| {
            let level: Vec<&String> = order
                .iter()
                .copied()
                .filter(|usr| by_usr[*usr].0.path.len() == depth)
                .collect();
            let assigned = assign_level(&level, live, parent_usr, &ids);
            ids.into_iter().chain(assigned).collect()
        })
}

/// Assigns the ids of one depth. Symbols that share a base id are told apart by their parameter
/// types or static-ness, and then by a number when those do not separate them.
fn assign_level(
    level: &[&String],
    live: &Live,
    parent_usr: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
) -> Vec<(String, String)> {
    let by_usr = &live.by_usr;
    let keyed: Vec<((String, usize), &String)> = level
        .iter()
        .enumerate()
        .map(|(i, usr)| {
            let (s, module) = &by_usr[*usr];
            ((base_id(s, module, usr, parent_usr, ids), i), *usr)
        })
        .collect::<BTreeMap<_, _>>()
        .into_iter()
        .collect();
    keyed
        .chunk_by(|a, b| a.0.0 == b.0.0)
        .flat_map(|group| assign_group(group, live))
        .collect()
}

/// The ids of the symbols that share one base id, sorted by their disambiguators first.
fn assign_group(group: &[((String, usize), &String)], live: &Live) -> Vec<(String, String)> {
    let base = group[0].0.0.clone();
    match group {
        [(_, usr)] => vec![(usr.to_string(), base)],
        _ => {
            let keyed: Vec<(String, &String)> = group
                .iter()
                .map(|(_, usr)| (disambiguator(&live.by_usr[*usr].0), *usr))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            number(&keyed, &base, 0, BTreeSet::new())
        }
    }
}

/// Gives each sorted symbol its id: the base with its disambiguator when that is free, otherwise
/// the base with its position. Positions count from `n`.
fn number(
    keyed: &[(String, &String)],
    base: &str,
    n: usize,
    used: BTreeSet<String>,
) -> Vec<(String, String)> {
    match keyed.split_first() {
        None => vec![],
        Some(((dis, usr), rest)) => {
            let candidate = format!("{base}~{dis}");
            let id = if !dis.is_empty() && !used.contains(&candidate) {
                candidate
            } else {
                format!("{base}~{n}")
            };
            let used: BTreeSet<String> = used.into_iter().chain(once(id.clone())).collect();
            once((usr.to_string(), id))
                .chain(number(rest, base, n + 1, used))
                .collect()
        }
    }
}

/// The id before any collision suffix: the parent's id plus the last name for a member, or the
/// module plus the qualified name otherwise. An extension member takes the extended module.
fn base_id(
    s: &Sym,
    module: &str,
    usr: &str,
    parents: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
) -> String {
    let last = s.path.last().cloned().unwrap_or_default();
    let suffix = if s.kind.identifier == "swift.extension" {
        "#extension"
    } else {
        ""
    };
    match parents.get(usr).and_then(|p| ids.get(p)) {
        Some(pid) => format!("{pid}.{last}{suffix}"),
        None => {
            let prefix = s
                .ext_info
                .as_ref()
                .and_then(|e| e.module.clone())
                .unwrap_or_else(|| module.to_string());
            format!("{prefix}.{}{suffix}", s.path.join("."))
        }
    }
}

/// The parameter types and the return type, with a `static:` prefix for type members. Used only
/// to tell colliding ids apart.
fn disambiguator(s: &Sym) -> String {
    let text = frag_text(&s.decl);
    let out = match parse_callable(s, &text) {
        Some((params, tail)) => {
            let tys = params
                .iter()
                .map(|p| p.ty.as_ref().map(|t| t.text.clone()).unwrap_or_default())
                .collect::<Vec<_>>()
                .join(",");
            match tail.returns {
                Some(r) => format!("{tys}->{}", r.text),
                None => tys,
            }
        }
        None => property_type(s, &text).unwrap_or_default(),
    };
    if s.kind.identifier.contains("type.") {
        format!("static:{out}")
    } else {
        out
    }
}

/// Builds the record of every live symbol, keyed by its id, with its parent and its requirement.
///
/// A symbol whose parent is not in the input keeps its would-be container id in `ext["container"]`.
/// A protocol requirement is marked `required` or `optional`, and an optional one gains the
/// `optional` modifier.
fn build_all(
    live: &Live,
    links: &Links,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> (BTreeMap<String, Symbol>, Vec<Unresolved>) {
    let built: Vec<((String, Symbol), Option<Unresolved>)> = live
        .by_usr
        .iter()
        .map(|(usr, (s, _))| {
            let id = ids[usr].clone();
            let (sym, unresolved) = build_symbol(s, &id, own, ids);
            let parent = links.parent_usr.get(usr).and_then(|p| ids.get(p)).cloned();
            let container = (parent.is_none() && s.path.len() > 1).then(|| {
                id.rsplit_once('.')
                    .map(|x| x.0.to_string())
                    .unwrap_or_default()
            });
            let requirement = links.req_kind.get(usr).copied();
            let modifiers = sym
                .modifiers
                .iter()
                .cloned()
                .chain((requirement == Some("optional")).then(|| "optional".to_string()))
                .collect();
            let ext = sym
                .ext
                .clone()
                .into_iter()
                .chain(container.map(|c| ("container".to_string(), ext::text(&c))))
                .chain(requirement.map(|k| ("protocol_requirement".to_string(), ext::text(k))))
                .collect();
            (
                (
                    id,
                    Symbol {
                        parent,
                        modifiers,
                        ext,
                        ..sym
                    },
                ),
                unresolved,
            )
        })
        .collect();
    let (symbols, unresolved): (Vec<(String, Symbol)>, Vec<Option<Unresolved>>) =
        built.into_iter().unzip();
    (
        symbols.into_iter().collect(),
        unresolved.into_iter().flatten().collect(),
    )
}

/// Builds the record of one live symbol from its declaration: kind, visibility, modifiers,
/// attributes and the parts that depend on the kind. An unmapped kind is reported as unresolved.
fn build_symbol(
    s: &Sym,
    id: &str,
    own: &BTreeSet<String>,
    ids: &BTreeMap<String, String>,
) -> (Symbol, Option<Unresolved>) {
    let last = s.path.last().cloned().unwrap_or_default();
    let name = last.split('(').next().unwrap_or(&last).to_string();
    let text = frag_text(&s.decl);
    let kid = s.kind.identifier.as_str();
    let kind = kind_of(kid, s.path.len() > 1);
    let unresolved = (kind == Kind::Other).then(|| Unresolved {
        symbol: Some(id.into()),
        reason: format!("unmapped symbol kind {kid}"),
    });
    let (visibility, extra) = visibility(&s.access);
    let intro = intro_index(s);
    let intro_word = intro.map(|i| s.decl[i].spelling.as_str());
    let kind = if intro_word == Some("let") && kid == "swift.var" {
        Kind::Constant
    } else {
        kind
    };
    let lk = lookup(s);
    let (type_params, type_ext) = type_params(s, &text, &lk, ids, own);
    let (signature, callable_ext, callable_mods) = match parse_callable_full(s, &text, ids, own) {
        Some(parsed) => apply_callable(s, &text, intro, parsed),
        None => (None, Ext::new(), vec![]),
    };
    let value = (kid == "swift.enum.case")
        .then(|| enum_value(s, &text, intro))
        .flatten();
    let ty = declared_type(s, kid, &text, &lk, ids, own);
    let modifiers = first_of(
        keyword_modifiers(s, kid, intro, extra)
            .into_iter()
            .chain(callable_mods)
            .collect(),
        |m| m.clone(),
    );
    let ext: Ext = callable_ext
        .into_iter()
        .chain(type_ext)
        .chain(annotate_ext(s, kid, &text))
        .collect();
    let symbol = Symbol {
        id: id.into(),
        kind,
        name: name.clone(),
        parent: None,
        visibility,
        modifiers,
        type_params,
        supertypes: vec![],
        signature,
        ty,
        value,
        deprecated: deprecation(&s.availability),
        internal: s.spi == Some(true) || name.starts_with('_'),
        docs: s.doc.as_ref().map(|d| {
            d.lines
                .iter()
                .map(|l| l.text.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        }),
        annotations: s
            .decl
            .iter()
            .filter(|f| f.kind == "attribute")
            .map(|f| f.spelling.clone())
            .collect(),
        location: None,
        ext,
    };
    (symbol, unresolved)
}

/// The kind of a `swift.*` kind. A function outside any type is a function, inside one it is a
/// method.
fn kind_of(id: &str, has_parent: bool) -> Kind {
    match id {
        "swift.struct" => Kind::Struct,
        "swift.class" => Kind::Class,
        "swift.enum" => Kind::Enum,
        "swift.protocol" => Kind::Protocol,
        "swift.typealias" | "swift.associatedtype" => Kind::TypeAlias,
        "swift.enum.case" => Kind::EnumCase,
        "swift.init" => Kind::Constructor,
        "swift.method"
        | "swift.type.method"
        | "swift.subscript"
        | "swift.type.subscript"
        | "swift.deinit" => Kind::Method,
        "swift.func" | "swift.func.op" => {
            if has_parent {
                Kind::Method
            } else {
                Kind::Function
            }
        }
        "swift.property" | "swift.type.property" => Kind::Property,
        "swift.var" => Kind::Variable,
        "swift.ivar" => Kind::Field,
        "swift.macro" => Kind::Macro,
        "swift.extension" => Kind::Extension,
        _ => Kind::Other,
    }
}

/// The visibility of an access word, and the modifier it adds: `open` is public, `package` is
/// internal, `fileprivate` is private.
fn visibility(access: &str) -> (Visibility, Option<&'static str>) {
    match access {
        "public" => (Visibility::Public, None),
        "open" => (Visibility::Public, Some("open")),
        "package" => (Visibility::Internal, Some("package")),
        "internal" => (Visibility::Internal, None),
        "fileprivate" => (Visibility::Private, Some("fileprivate")),
        "private" => (Visibility::Private, None),
        _ => (Visibility::Unknown, None),
    }
}

/// The modifiers before the introducer, plus the access modifier and an implied `static`. A `let`
/// introducer of a variable is kept as a modifier, and an actor's introducer too.
fn keyword_modifiers(s: &Sym, kid: &str, intro: Option<usize>, extra: Option<&str>) -> Vec<String> {
    let before = intro
        .map(|i| &s.decl[..i])
        .unwrap_or(&[])
        .iter()
        .filter(|f| f.kind == "keyword")
        .map(|f| f.spelling.clone());
    let introducer = intro
        .map(|i| s.decl[i].spelling.as_str())
        .filter(|w| matches!(*w, "actor" | "let"))
        .map(String::from);
    let mods: Vec<String> = extra
        .map(String::from)
        .into_iter()
        .chain(before)
        .chain(introducer)
        .collect();
    let implied_static =
        kid.contains(".type.") && !mods.iter().any(|m| m == "static" || m == "class");
    mods.into_iter()
        .chain(implied_static.then(|| "static".to_string()))
        .collect()
}

/// The deprecation an availability list implies, or `None` when no entry is unconditionally
/// deprecated. The page's badge gives no version or message, so the deprecation carries neither.
fn deprecation(avail: &[Availability]) -> Option<Deprecation> {
    avail
        .iter()
        .any(|a| a.unconditionally_deprecated)
        .then_some(Deprecation {
            message: None,
            since: None,
            for_removal: false,
        })
}

/// Whether a generic constraint kind is a bound on a parameter.
fn is_bound(kind: &str) -> bool {
    matches!(kind, "conformance" | "superclass")
}

/// The generic parameters a symbol declares, each with the bounds written on it, and the extension
/// entries for the constraints that are not plain bounds and for the `where` clause of the
/// declaration.
fn type_params(
    s: &Sym,
    text: &str,
    lk: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> (Vec<TypeParam>, Ext) {
    let declared: Vec<&str> = s
        .decl
        .iter()
        .filter(|f| f.kind == "genericParameter")
        .map(|f| f.spelling.as_str())
        .collect();
    let generics = s.generics.as_ref();
    let params = generics
        .map(|g| {
            g.parameters
                .iter()
                .filter(|p| declared.contains(&p.name.as_str()))
                .map(|p| TypeParam {
                    name: p.name.clone(),
                    bounds: g
                        .constraints
                        .iter()
                        .filter(|c| c.lhs == p.name && is_bound(&c.kind))
                        .map(|c| make_type(&c.rhs, lk, ids, own))
                        .collect(),
                    variance: None,
                    default: None,
                })
                .collect()
        })
        .unwrap_or_default();
    let other: Vec<&GConstraint> = generics
        .map(|g| {
            g.constraints
                .iter()
                .filter(|c| !(declared.contains(&c.lhs.as_str()) && is_bound(&c.kind)))
                .collect()
        })
        .unwrap_or_default();
    let constraints =
        (!other.is_empty()).then(|| ("constraints".to_string(), ext::constraints(other)));
    let where_clause = text
        .find(" where ")
        .map(|w| ("where".to_string(), ext::text(&norm(&text[w + 7..]))));
    (
        params,
        constraints.into_iter().chain(where_clause).collect(),
    )
}

/// Records the signature of a callable, with its call-site labels, its `async` and `rethrows`
/// modifiers and, for an initializer, its failable marker. An enum case without an associated value
/// keeps no signature.
fn apply_callable(
    s: &Sym,
    text: &str,
    intro: Option<usize>,
    (params, tail, labels): (Vec<Param>, Tail, Vec<String>),
) -> (Option<Signature>, Ext, Vec<String>) {
    let kid = s.kind.identifier.as_str();
    let labels_entry = ((kid != "swift.enum.case" && kid != "swift.macro") || !params.is_empty())
        .then(|| {
            (
                "param_labels".to_string(),
                ext::array(labels.iter().map(|l| ext::text(l))),
            )
        });
    let mods: Vec<String> = tail
        .is_async
        .then_some("async")
        .into_iter()
        .chain(tail.rethrows.then_some("rethrows"))
        .map(String::from)
        .collect();
    let failable_entry = (kid == "swift.init")
        .then(|| failable(s, text, intro))
        .flatten()
        .map(|c| ("failable".to_string(), ext::text(&c.to_string())));
    let has_sig = kid != "swift.enum.case" || !params.is_empty();
    let signature = has_sig.then(|| Signature {
        params,
        returns: tail.returns,
        throws: tail.throws,
    });
    let ext = labels_entry.into_iter().chain(failable_entry).collect();
    (signature, ext, mods)
}

/// The written type of a property, variable or constant, or of a typealias (its right-hand side,
/// without a `where` clause). Other kinds have none.
fn declared_type(
    s: &Sym,
    kid: &str,
    text: &str,
    lk: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> Option<TypeRef> {
    match kid {
        "swift.property" | "swift.type.property" | "swift.var" | "swift.ivar" => {
            property_type(s, text).map(|t| make_type(&t, lk, ids, own))
        }
        "swift.typealias" => find_top(text, " = ").map(|p| {
            let t = &text[p + 3..];
            make_type(t.split(" where ").next().unwrap_or(t), lk, ids, own)
        }),
        _ => None,
    }
}

/// The facts a symbol record carries beside its declaration: the raw symbol, its USR, its kind and
/// its access level as they were written, next to the normalised declaration text, and the
/// extended type of a member of an extension.
fn annotate_ext(s: &Sym, kid: &str, text: &str) -> Ext {
    let availability =
        (!s.availability.is_empty()).then(|| ("availability", ext::availability(&s.availability)));
    let module = s
        .ext_info
        .as_ref()
        .and_then(|e| e.module.as_deref())
        .map(|m| ("extended_module", ext::text(m)));
    let type_kind = s
        .ext_info
        .as_ref()
        .and_then(|e| e.type_kind.as_deref())
        .map(|t| ("extended_type_kind", ext::text(t)));
    [
        availability,
        Some(("swift_symbol", ext::symbol(s))),
        Some(("usr", ext::text(&s.identifier.precise))),
        Some(("swift_kind", ext::text(kid))),
        Some(("access_level", ext::text(&s.access))),
        Some(("declaration", ext::text(&norm(text)))),
        module,
        type_kind,
    ]
    .into_iter()
    .flatten()
    .map(|(key, value)| (key.to_string(), value))
    .collect()
}

/// The supertype a conformance or inheritance points to. A target in the input is internal and
/// carries its id. Otherwise the name comes from the fallback, or from the USR, and the origin is
/// `Builtin` for the standard library and `External` for the rest.
fn supertype_type(
    r: &Rel,
    live: &Live,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> TypeRef {
    match ids.get(&r.target) {
        Some(tid) => TypeRef {
            origin: Origin::Internal,
            target: Some(tid.clone()),
            ..TypeRef::text(live.by_usr[&r.target].0.path.join("."))
        },
        None => {
            let text = r
                .fallback
                .clone()
                .or_else(|| demangle(&r.target))
                .unwrap_or_else(|| r.target.clone());
            let origin = if text.starts_with("Swift.") {
                Origin::Builtin
            } else {
                match classify(&r.target, own) {
                    Origin::Builtin | Origin::Unknown => Origin::External,
                    other => other,
                }
            };
            TypeRef {
                origin,
                ..TypeRef::text(text)
            }
        }
    }
}

/// The unresolved entry for a relationship whose source symbol is not in the input.
fn unknown_source(r: &Rel) -> Unresolved {
    Unresolved {
        symbol: None,
        reason: format!("{} relationship with unknown source {}", r.kind, r.source),
    }
}

/// The effect one relationship has on the symbols, or none.
fn effect(
    r: &Rel,
    live: &Live,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> Option<Effect> {
    let src_id = ids.get(&r.source);
    match r.kind.as_str() {
        "memberOf" | "requirementOf" | "optionalRequirementOf" => src_id
            .is_none()
            .then(|| Effect::Unresolved(unknown_source(r))),
        "conformsTo" | "inheritsFrom" => match src_id {
            None => Some(Effect::Unresolved(unknown_source(r))),
            Some(sid) => {
                let relation = if r.kind == "conformsTo" {
                    "conforms"
                } else {
                    "extends"
                };
                Some(Effect::Supertype(
                    sid.clone(),
                    Supertype {
                        relation: relation.into(),
                        ty: supertype_type(r, live, ids, own),
                    },
                ))
            }
        },
        "overrides" | "defaultImplementationOf" => src_id.map(|sid| {
            let name = match ids.get(&r.target) {
                Some(t) => t.clone(),
                None => r.fallback.clone().unwrap_or_else(|| r.target.clone()),
            };
            let key = if r.kind == "overrides" {
                "overrides"
            } else {
                "default_implementation_of"
            };
            Effect::Ext(sid.clone(), key.into(), ext::text(&name))
        }),
        "extensionTo" => src_id.map(|sid| {
            let name = r.fallback.clone().unwrap_or_else(|| r.target.clone());
            Effect::Ext(sid.clone(), "extends".into(), ext::text(&name))
        }),
        other => Some(Effect::Unresolved(Unresolved {
            symbol: src_id.cloned(),
            reason: format!("unmapped relationship kind {other}"),
        })),
    }
}

/// Reads every relationship of the graphs into the supertypes and extension entries it adds, and
/// the relationships it cannot place.
fn attach_relations(
    graphs: &[Graph],
    live: &Live,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> Attached {
    let effects: Vec<Effect> = kept_relations(graphs, live)
        .into_iter()
        .filter_map(|r| effect(r, live, ids, own))
        .collect();
    Attached {
        supers: effects
            .iter()
            .filter_map(|e| match e {
                Effect::Supertype(sid, sup) => Some((sid.clone(), sup.clone())),
                _ => None,
            })
            .collect(),
        ext: effects
            .iter()
            .filter_map(|e| match e {
                Effect::Ext(sid, key, value) => Some(((sid.clone(), key.clone()), value.clone())),
                _ => None,
            })
            .collect(),
        unresolved: effects
            .into_iter()
            .filter_map(|e| match e {
                Effect::Unresolved(u) => Some(u),
                _ => None,
            })
            .collect(),
    }
}

/// Keeps the raw records that have no symbol of their own, as written: the synthesized symbols, and
/// every relationship record, each once. A relationship goes on its source symbol.
fn raw_records(
    graphs: &[Graph],
    ids: &BTreeMap<String, String>,
    synth_usrs: &BTreeSet<String>,
) -> Raw {
    let items: Vec<(String, RawItem)> = graphs
        .iter()
        .flat_map(|g| {
            let synthesized = g
                .symbols
                .iter()
                .filter(move |s| synth_usrs.contains(&s.identifier.precise))
                .map(|s| {
                    let record = ext::symbol(s);
                    (record.to_string(), RawItem::Synthesized(record))
                });
            let relations = g.relationships.iter().map(|r| {
                let record = ext::relation(r);
                (
                    record.to_string(),
                    RawItem::Relation(r.source.clone(), record),
                )
            });
            synthesized.chain(relations)
        })
        .collect();
    let kept = first_of(items, |(key, _)| key.clone());
    let relations: Vec<(Option<String>, Value)> = kept
        .iter()
        .filter_map(|(_, item)| match item {
            RawItem::Relation(source, record) => Some((ids.get(source).cloned(), record.clone())),
            RawItem::Synthesized(_) => None,
        })
        .collect();
    Raw {
        attached: relations
            .iter()
            .filter_map(|(id, record)| id.clone().map(|id| (id, record.clone())))
            .collect(),
        loose: relations
            .iter()
            .filter(|(id, _)| id.is_none())
            .map(|(_, record)| record.clone())
            .collect(),
        synthesized: kept
            .iter()
            .filter_map(|(_, item)| match item {
                RawItem::Synthesized(record) => Some(record.clone()),
                RawItem::Relation(..) => None,
            })
            .collect(),
    }
}

/// Puts the relationships, the raw records and the supertypes onto the built symbols. The first
/// symbol also carries the graph headers and the records that have no symbol of their own.
fn finish_symbols(
    built: BTreeMap<String, Symbol>,
    attached: &Attached,
    raw: &Raw,
    graphs: &[Graph],
) -> BTreeMap<String, Symbol> {
    let supers = file(attached.supers.clone());
    let records = file(raw.attached.clone());
    let first_extras: Ext = [
        Some((
            "swift_graphs",
            ext::array(graphs.iter().map(ext::graph_head)),
        )),
        (!raw.loose.is_empty()).then(|| {
            (
                "swift_relationships_unattached",
                ext::array(raw.loose.clone()),
            )
        }),
        (!raw.synthesized.is_empty()).then(|| {
            (
                "swift_synthesized_symbols",
                ext::array(raw.synthesized.clone()),
            )
        }),
    ]
    .into_iter()
    .flatten()
    .map(|(key, value)| (key.to_string(), value))
    .collect();
    built
        .into_iter()
        .enumerate()
        .map(|(i, (id, sym))| {
            let supertypes = dedup_supertypes(filed(&supers, &id));
            let relation_ext = attached
                .ext
                .range((id.clone(), String::new())..)
                .take_while(|((sid, _), _)| *sid == id)
                .map(|((_, key), value)| (key.clone(), value.clone()));
            let attached_records = filed(&records, &id);
            let records_entry = (!attached_records.is_empty()).then(|| {
                (
                    "swift_relationships".to_string(),
                    ext::array(attached_records),
                )
            });
            let first = if i == 0 {
                first_extras.clone()
            } else {
                Ext::new()
            };
            let ext: Ext = sym
                .ext
                .clone()
                .into_iter()
                .chain(relation_ext)
                .chain(records_entry)
                .chain(first)
                .collect();
            (
                id,
                Symbol {
                    supertypes,
                    ext,
                    ..sym
                },
            )
        })
        .collect()
}

/// Sorts the supertypes by relation and text, keeping the first of each pair.
fn dedup_supertypes(list: Vec<Supertype>) -> Vec<Supertype> {
    list.into_iter()
        .rev()
        .map(|s| ((s.relation.clone(), s.ty.text.clone()), s))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect()
}

#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
