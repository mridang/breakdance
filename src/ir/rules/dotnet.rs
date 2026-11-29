//! .NET breakage rules over the IR. A C# public API change breaks callers when it removes or
//! narrows a member, adds a parameter callers must pass, seals, abstracts or un-virtualises a
//! member, changes static-ness or kind, removes a property setter, adds an abstract member to an
//! interface that others implement, or adds a constraint to a type parameter. Changing a type, a
//! return type, a parameter type or a base list is only a review finding.
//!
//! Only API symbols take part: public or protected and not hidden by `EditorBrowsable(Never)`
//! (the adapter's `internal` flag). A hidden or internal symbol never breaks a consumer.
//! Each rule loads both snapshots once with bulk typed queries and compares them by qualified
//! name. The comparisons are the same ones the former native diff made, except where a .NET rule is
//! stricter or looser; see the research notes.

use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use crate::ir::schema::{
    IrAttribute, IrModifier, IrParam, IrRelation, IrSignature, IrSymbol, IrType, IrTypeParam,
    IrTypeParamBound, SymbolRow, symbols_of,
};
use crate::ir::vocab::{SymbolKind, Visibility};
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::{Connection, Row};
use sea_query::{Expr, ExprTrait, Iden, Query, SelectStatement};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::Hash;
use std::marker::PhantomData;

/// One symbol as the rules compare it.
#[derive(Debug, Clone)]
struct Member {
    qualified: String,
    kind: Option<SymbolKind>,
    /// The kind word a message prints: the SCIP name, or the raw word when the kind is unknown.
    kind_word: String,
    visibility: Option<Visibility>,
    internal: bool,
    parent: Option<String>,
    file: Option<String>,
    line: Option<i64>,
    /// Raw modifier keywords as the language wrote them (`abstract`, `static`, `sealed`, ...).
    modifiers: BTreeSet<String>,
    ty: Option<String>,
    /// `None` when the symbol has no signature; `Some(returns)` when it has one.
    signature: Option<Option<String>>,
    params: Vec<ParamSide>,
    supertypes: BTreeSet<(String, String)>,
    type_params: Vec<TypeParamSide>,
    /// Visibility word of a property's setter, `None` when there is no setter.
    setter: Option<String>,
    /// Written value of a symbol that carries one (a `const` field).
    value: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct ParamSide {
    name: String,
    optional: bool,
    ty: Option<String>,
    /// The raw parameter kind as the snapshot spells it (`by_ref`, `out`, `variadic`, ...).
    kind: String,
    /// The written default value, `None` when there is none.
    default: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct TypeParamSide {
    name: String,
    bounds: Vec<String>,
}

/// Every symbol of one snapshot, keyed by qualified name.
type Side = BTreeMap<String, Member>;

impl Member {
    /// Public or protected and not hidden: part of the API a consumer can call.
    fn is_api(&self) -> bool {
        matches!(
            self.visibility,
            Some(Visibility::Public | Visibility::Protected)
        ) && !self.internal
    }

    fn has(&self, word: &str) -> bool {
        self.modifiers.contains(word)
    }

    fn param(&self, name: &str) -> Option<&ParamSide> {
        self.params.iter().find(|p| p.name == name)
    }

    /// A hit located at this member, with the placeholder values the rule adds.
    fn hit(&self, extra: Vec<(&'static str, String)>) -> Hit {
        Hit {
            symbol: self.qualified.clone(),
            kind: self.kind_word.clone(),
            file: self.file.clone(),
            line: self.line,
            extra,
        }
    }
}

/// What a rule found before it becomes a `Finding`.
struct Hit {
    symbol: String,
    kind: String,
    file: Option<String>,
    line: Option<i64>,
    extra: Vec<(&'static str, String)>,
}

/// One breakage class: its id, severity, message and the comparison that finds it.
trait Spec {
    const ID: &'static str;
    const SEVERITY: Severity;
    const MESSAGE: &'static str;
    fn hits(old: &Side, new: &Side) -> Vec<Hit>;
}

/// Adapts a `Spec` to the `Rule` trait.
struct Typed<S>(PhantomData<S>);

impl<S: Spec + 'static> Typed<S> {
    fn boxed() -> Box<dyn Rule> {
        Box::new(Typed::<S>(PhantomData))
    }
}

impl<S: Spec + 'static> Rule for Typed<S> {
    fn id(&self) -> &'static str {
        S::ID
    }

    fn severity(&self) -> Severity {
        S::SEVERITY
    }

    fn message(&self) -> &'static str {
        S::MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = load(conn, pair.old)?;
        let new = load(conn, pair.new)?;
        Ok(S::hits(&old, &new)
            .into_iter()
            .map(|hit| finding::<S>(hit))
            .collect())
    }
}

fn finding<S: Spec>(hit: Hit) -> Finding {
    let mut vars: Vec<(&str, &str)> =
        vec![("kind", hit.kind.as_str()), ("symbol", hit.symbol.as_str())];
    vars.extend(hit.extra.iter().map(|(key, value)| (*key, value.as_str())));
    Finding {
        rule: S::ID,
        severity: S::SEVERITY,
        message: render(S::MESSAGE, &vars),
        symbol: hit.symbol.clone(),
        file: hit.file,
        line: hit.line,
    }
}

/// The rules of the .NET language, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Typed::<PublicRemoved>::boxed(),
        Typed::<ProtectedRemoved>::boxed(),
        Typed::<VisibilityNarrowed>::boxed(),
        Typed::<KindChanged>::boxed(),
        Typed::<RequiredParameterAdded>::boxed(),
        Typed::<SealedAdded>::boxed(),
        Typed::<AbstractAdded>::boxed(),
        Typed::<VirtualRemoved>::boxed(),
        Typed::<StaticChanged>::boxed(),
        Typed::<InterfaceMemberAdded>::boxed(),
        Typed::<SetterRemoved>::boxed(),
        Typed::<TypeConstraintAdded>::boxed(),
        Typed::<TypeChanged>::boxed(),
        Typed::<ReturnTypeChanged>::boxed(),
        Typed::<ParameterTypeChanged>::boxed(),
        Typed::<ParameterRemoved>::boxed(),
        Typed::<SupertypesChanged>::boxed(),
        Typed::<TypeParametersChanged>::boxed(),
        Typed::<ReadonlyAdded>::boxed(),
        Typed::<ConstantValueChanged>::boxed(),
        Typed::<ParameterChangedDefault>::boxed(),
        Typed::<ParameterBecameRequired>::boxed(),
        Typed::<ParameterKindChanged>::boxed(),
        Typed::<ParameterByReferenceChanged>::boxed(),
    ]
}

// ----- loading -----

fn rows<T>(
    conn: &Connection,
    query: &SelectStatement,
    map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    db::fetch(conn, query, map).context("reading the IR for a .NET rule")
}

/// Rows of `table` for one snapshot, each joined to its symbol. `cols` are columns of `table`.
fn under_symbol<T: Iden + Copy + 'static>(
    table: T,
    symbol_col: T,
    cols: &[T],
    snapshot: i64,
) -> SelectStatement {
    let mut query = Query::select();
    query
        .columns(cols.iter().map(|col| (table, *col)))
        .from(table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((table, symbol_col)).equals((IrSymbol::Table, IrSymbol::Id)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot));
    query
}

/// Bounds of the type parameters of one snapshot: type parameter id, position, bound type id.
fn bounds_under(snapshot: i64) -> SelectStatement {
    let mut query = Query::select();
    query
        .columns([
            (IrTypeParamBound::Table, IrTypeParamBound::TypeParamId),
            (IrTypeParamBound::Table, IrTypeParamBound::Position),
            (IrTypeParamBound::Table, IrTypeParamBound::TypeId),
        ])
        .from(IrTypeParamBound::Table)
        .inner_join(
            IrTypeParam::Table,
            Expr::col((IrTypeParamBound::Table, IrTypeParamBound::TypeParamId))
                .equals((IrTypeParam::Table, IrTypeParam::Id)),
        )
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrTypeParam::Table, IrTypeParam::SymbolId))
                .equals((IrSymbol::Table, IrSymbol::Id)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot));
    query
}

fn types_table() -> SelectStatement {
    let mut query = Query::select();
    query
        .columns([IrType::Id, IrType::Text])
        .from(IrType::Table);
    query
}

/// Groups `(owner, position, value)` rows by owner, each group in position order.
fn ordered<K: Hash + Eq, V>(mut items: Vec<(K, i64, V)>) -> HashMap<K, Vec<V>> {
    items.sort_by_key(|(_, position, _)| *position);
    let mut out: HashMap<K, Vec<V>> = HashMap::new();
    for (owner, _, value) in items {
        out.entry(owner).or_default().push(value);
    }
    out
}

fn member(row: &SymbolRow, types: &HashMap<i64, String>) -> Member {
    Member {
        qualified: row.qualified_name.clone(),
        kind: row.kind,
        kind_word: row
            .kind
            .map(|k| k.as_str().to_owned())
            .unwrap_or_else(|| row.source_kind.clone()),
        visibility: row.visibility,
        internal: row.internal,
        parent: row.parent_name.clone(),
        file: row.file.clone(),
        line: row.line,
        modifiers: BTreeSet::new(),
        ty: row.type_id.and_then(|t| types.get(&t).cloned()),
        signature: None,
        params: Vec::new(),
        supertypes: BTreeSet::new(),
        type_params: Vec::new(),
        setter: None,
        value: row.value.clone(),
    }
}

/// Reads one snapshot into the members the rules compare. Each table is read with one bulk query.
fn load(conn: &Connection, snapshot: i64) -> Result<Side> {
    let types: HashMap<i64, String> = rows(conn, &types_table(), |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    })?
    .into_iter()
    .collect();

    let mut by_id: HashMap<i64, Member> = symbols_of(conn, snapshot)?
        .iter()
        .map(|row| (row.id, member(row, &types)))
        .collect();

    let modifiers = rows(
        conn,
        &under_symbol(
            IrModifier::Table,
            IrModifier::SymbolId,
            &[IrModifier::SymbolId, IrModifier::SourceKeyword],
            snapshot,
        ),
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
    )?;
    for (id, word) in modifiers {
        if let Some(m) = by_id.get_mut(&id) {
            m.modifiers.insert(word);
        }
    }

    let params = rows(
        conn,
        &under_symbol(
            IrParam::Table,
            IrParam::SymbolId,
            &[
                IrParam::SymbolId,
                IrParam::Position,
                IrParam::Name,
                IrParam::Optional,
                IrParam::TypeId,
                IrParam::SourceKind,
                IrParam::DefaultText,
            ],
            snapshot,
        ),
        |r| {
            let side = ParamSide {
                name: r.get(2)?,
                optional: r.get::<_, i64>(3)? != 0,
                ty: r
                    .get::<_, Option<i64>>(4)?
                    .and_then(|t| types.get(&t).cloned()),
                kind: r.get(5)?,
                default: r.get(6)?,
            };
            Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, side))
        },
    )?;
    for (id, sides) in ordered(params) {
        if let Some(m) = by_id.get_mut(&id) {
            m.params = sides;
        }
    }

    let signatures = rows(
        conn,
        &under_symbol(
            IrSignature::Table,
            IrSignature::SymbolId,
            &[IrSignature::SymbolId, IrSignature::ReturnsTypeId],
            snapshot,
        ),
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?)),
    )?;
    for (id, returns) in signatures {
        if let Some(m) = by_id.get_mut(&id) {
            m.signature = Some(returns.and_then(|t| types.get(&t).cloned()));
        }
    }

    let relations = rows(
        conn,
        &under_symbol(
            IrRelation::Table,
            IrRelation::SymbolId,
            &[
                IrRelation::SymbolId,
                IrRelation::SourceRelation,
                IrRelation::TypeId,
            ],
            snapshot,
        ),
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        },
    )?;
    for (id, relation, ty) in relations {
        if let Some(m) = by_id.get_mut(&id) {
            let text = types.get(&ty).cloned().unwrap_or_default();
            m.supertypes.insert((relation, text));
        }
    }

    let bounds = ordered(
        rows(conn, &bounds_under(snapshot), |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?
        .into_iter()
        .map(|(param, position, ty)| {
            let text = types.get(&ty).cloned().unwrap_or_default();
            (param, position, text)
        })
        .collect(),
    );

    let type_params = ordered(rows(
        conn,
        &under_symbol(
            IrTypeParam::Table,
            IrTypeParam::SymbolId,
            &[
                IrTypeParam::SymbolId,
                IrTypeParam::Position,
                IrTypeParam::Id,
                IrTypeParam::Name,
            ],
            snapshot,
        ),
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                (r.get::<_, i64>(2)?, r.get::<_, String>(3)?),
            ))
        },
    )?);
    for (id, params) in type_params {
        if let Some(m) = by_id.get_mut(&id) {
            m.type_params = params
                .into_iter()
                .map(|(param_id, name)| TypeParamSide {
                    name,
                    bounds: bounds.get(&param_id).cloned().unwrap_or_default(),
                })
                .collect();
        }
    }

    let mut setter_query = under_symbol(
        IrAttribute::Table,
        IrAttribute::SymbolId,
        &[IrAttribute::SymbolId, IrAttribute::Value],
        snapshot,
    );
    setter_query.and_where(Expr::col((IrAttribute::Table, IrAttribute::Key)).eq("ext.setter"));
    for (id, value) in rows(conn, &setter_query, |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    })? {
        if let Some(m) = by_id.get_mut(&id) {
            // The adapter stores the accessor visibility as a JSON string, or null when absent.
            m.setter = serde_json::from_str::<Value>(&value)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned));
        }
    }

    Ok(by_id
        .into_values()
        .map(|m| (m.qualified.clone(), m))
        .collect())
}

// ----- comparison helpers -----

fn rank(v: Visibility) -> u8 {
    match v {
        Visibility::Public => 3,
        Visibility::Protected => 2,
        Visibility::Internal => 1,
        Visibility::Private => 0,
    }
}

/// Members that are API on the old side and present on the new side, by qualified name.
fn common<'a>(old: &'a Side, new: &'a Side) -> Vec<(&'a Member, &'a Member)> {
    old.values()
        .filter(|o| o.is_api())
        .filter_map(|o| new.get(&o.qualified).map(|n| (o, n)))
        .collect()
}

/// True when the old callable is still on the new side as the same overload with optional parameters
/// added at the end. Its qualified name changes with the parameter list, but every existing call
/// still compiles, so the old overload is not removed.
fn widened_by_optional(old: &Member, new: &Side) -> bool {
    let Some(name) = old.qualified.split('(').next() else {
        return false;
    };
    let count = old.params.len();
    new.values().any(|m| {
        m.qualified.split('(').next() == Some(name)
            && m.params.len() > count
            && m.params[..count]
                .iter()
                .zip(&old.params)
                .all(|(a, b)| a.ty == b.ty && a.kind == b.kind)
            && m.params[count..].iter().all(|p| p.optional)
    })
}

/// Members of the old side that the new side no longer has, when `keep` accepts them.
fn removed(old: &Side, new: &Side, keep: impl Fn(&Member) -> bool) -> Vec<Hit> {
    old.values()
        .filter(|m| keep(m) && !new.contains_key(&m.qualified) && !widened_by_optional(m, new))
        .map(|m| m.hit(Vec::new()))
        .collect()
}

fn text_or_none(text: &Option<String>) -> String {
    text.clone().unwrap_or_else(|| "<none>".to_owned())
}

/// Kinds that a consumer calls and an implementer must provide.
fn is_callable_member(kind: Option<SymbolKind>) -> bool {
    matches!(
        kind,
        Some(SymbolKind::Method | SymbolKind::Property | SymbolKind::Event | SymbolKind::Subscript)
    )
}

fn api_setter(word: &Option<String>) -> bool {
    matches!(
        word.as_deref(),
        Some("public" | "protected" | "protected internal")
    )
}

// ----- breaking rules -----

struct PublicRemoved;

impl Spec for PublicRemoved {
    const ID: &'static str = "OBJECT_REMOVED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "public {kind} {symbol} was removed";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        removed(old, new, |m| {
            m.visibility == Some(Visibility::Public) && !m.internal
        })
    }
}

struct ProtectedRemoved;

impl Spec for ProtectedRemoved {
    const ID: &'static str = "PROTECTED_OBJECT_REMOVED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "protected {kind} {symbol} was removed";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        removed(old, new, |m| {
            m.visibility == Some(Visibility::Protected) && !m.internal
        })
    }
}

struct VisibilityNarrowed;

impl Spec for VisibilityNarrowed {
    const ID: &'static str = "VISIBILITY_NARROWED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} was narrowed to {visibility}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            if let (Some(before), Some(after)) = (o.visibility, n.visibility)
                && rank(after) < rank(before)
            {
                out.push(n.hit(vec![("visibility", after.as_str().to_owned())]));
            }
        }
        out
    }
}

struct KindChanged;

impl Spec for KindChanged {
    const ID: &'static str = "KIND_CHANGED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} changed kind to {new_kind}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            if o.kind_word != n.kind_word {
                let mut hit = n.hit(vec![("new_kind", n.kind_word.clone())]);
                hit.kind = o.kind_word.clone();
                out.push(hit);
            }
        }
        out
    }
}

struct RequiredParameterAdded;

impl Spec for RequiredParameterAdded {
    const ID: &'static str = "REQUIRED_PARAMETER_ADDED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} gained the required parameter {param}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for p in &n.params {
                if !p.optional && o.param(&p.name).is_none() {
                    out.push(n.hit(vec![("param", p.name.clone())]));
                }
            }
        }
        out
    }
}

struct SealedAdded;

impl Spec for SealedAdded {
    const ID: &'static str = "SEALED_ADDED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} became sealed";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| !o.has("sealed") && n.has("sealed"))
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}

struct AbstractAdded;

impl Spec for AbstractAdded {
    const ID: &'static str = "ABSTRACT_ADDED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} became abstract";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| !o.has("abstract") && n.has("abstract"))
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}

struct VirtualRemoved;

impl Spec for VirtualRemoved {
    const ID: &'static str = "VIRTUAL_REMOVED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} is no longer virtual";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| {
                (o.has("virtual") || o.has("abstract"))
                    && !(n.has("virtual") || n.has("abstract") || n.has("override"))
            })
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}

struct StaticChanged;

impl Spec for StaticChanged {
    const ID: &'static str = "STATIC_CHANGED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} changed between static and instance";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| o.has("static") != n.has("static"))
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}

struct InterfaceMemberAdded;

impl Spec for InterfaceMemberAdded {
    const ID: &'static str = "INTERFACE_MEMBER_ADDED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str =
        "{kind} {symbol} was added to a type that others implement or inherit";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (qualified, n) in new {
            if old.contains_key(qualified)
                || !n.is_api()
                || !is_callable_member(n.kind)
                || n.has("static")
            {
                continue;
            }
            // The parent must already be API on the old side: a brand new type breaks nobody.
            let Some(parent) = n.parent.as_ref().and_then(|p| old.get(p)) else {
                continue;
            };
            if !parent.is_api() {
                continue;
            }
            let obliges_implementers =
                parent.kind == Some(SymbolKind::Interface) && !n.has("default");
            let abstract_in_base = n.has("abstract");
            if obliges_implementers || abstract_in_base {
                out.push(n.hit(Vec::new()));
            }
        }
        out
    }
}

struct SetterRemoved;

impl Spec for SetterRemoved {
    const ID: &'static str = "SETTER_REMOVED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} lost its setter";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| api_setter(&o.setter) && !api_setter(&n.setter))
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}

struct TypeConstraintAdded;

impl Spec for TypeConstraintAdded {
    const ID: &'static str = "TYPE_CONSTRAINT_ADDED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str =
        "{kind} {symbol} added a constraint to the type parameter {type_param}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            if o.type_params.len() != n.type_params.len() {
                continue;
            }
            for (before, after) in o.type_params.iter().zip(&n.type_params) {
                if before.name != after.name {
                    continue;
                }
                let added = after.bounds.iter().any(|b| !before.bounds.contains(b));
                if added {
                    out.push(n.hit(vec![("type_param", after.name.clone())]));
                }
            }
        }
        out
    }
}

// ----- review rules -----

struct TypeChanged;

impl Spec for TypeChanged {
    const ID: &'static str = "TYPE_CHANGED";
    const SEVERITY: Severity = Severity::Review;
    const MESSAGE: &'static str = "{kind} {symbol} changed type from {old} to {new}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| o.ty != n.ty)
            .map(|(o, n)| {
                n.hit(vec![
                    ("old", text_or_none(&o.ty)),
                    ("new", text_or_none(&n.ty)),
                ])
            })
            .collect()
    }
}

struct ReturnTypeChanged;

impl Spec for ReturnTypeChanged {
    const ID: &'static str = "RETURN_TYPE_CHANGED";
    const SEVERITY: Severity = Severity::Review;
    const MESSAGE: &'static str = "{kind} {symbol} changed return type from {old} to {new}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            if let (Some(before), Some(after)) = (&o.signature, &n.signature)
                && before != after
            {
                out.push(n.hit(vec![
                    ("old", text_or_none(before)),
                    ("new", text_or_none(after)),
                ]));
            }
        }
        out
    }
}

struct ParameterTypeChanged;

impl Spec for ParameterTypeChanged {
    const ID: &'static str = "PARAMETER_TYPE_CHANGED";
    const SEVERITY: Severity = Severity::Review;
    const MESSAGE: &'static str =
        "{kind} {symbol} changed the type of parameter {param} from {old} to {new}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for before in &o.params {
                if let Some(after) = n.param(&before.name)
                    && before.ty != after.ty
                {
                    out.push(n.hit(vec![
                        ("param", before.name.clone()),
                        ("old", text_or_none(&before.ty)),
                        ("new", text_or_none(&after.ty)),
                    ]));
                }
            }
        }
        out
    }
}

struct ParameterRemoved;

impl Spec for ParameterRemoved {
    const ID: &'static str = "PARAMETER_REMOVED";
    const SEVERITY: Severity = Severity::Review;
    const MESSAGE: &'static str = "{kind} {symbol} removed parameter {param}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for before in &o.params {
                if n.param(&before.name).is_none() {
                    out.push(n.hit(vec![("param", before.name.clone())]));
                }
            }
        }
        out
    }
}

struct SupertypesChanged;

impl Spec for SupertypesChanged {
    const ID: &'static str = "SUPERTYPES_CHANGED";
    const SEVERITY: Severity = Severity::Review;
    const MESSAGE: &'static str = "{kind} {symbol} changed its base types or interfaces";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| o.supertypes != n.supertypes)
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}

struct TypeParametersChanged;

impl Spec for TypeParametersChanged {
    const ID: &'static str = "TYPE_PARAMETERS_CHANGED";
    const SEVERITY: Severity = Severity::Review;
    const MESSAGE: &'static str = "{kind} {symbol} changed its type parameters";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let names = |m: &Member| {
            m.type_params
                .iter()
                .map(|t| t.name.clone())
                .collect::<Vec<_>>()
        };
        common(old, new)
            .into_iter()
            .filter(|(o, n)| names(o) != names(n))
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}

/// A parameter passed by reference (`ref`, `out`), or one that changes to or from that way.
fn is_by_ref(kind: &str) -> bool {
    matches!(kind, "by_ref" | "out")
}

struct ReadonlyAdded;

impl Spec for ReadonlyAdded {
    const ID: &'static str = "READONLY_ADDED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} became readonly";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| {
                n.kind == Some(SymbolKind::Field) && !o.has("readonly") && n.has("readonly")
            })
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}

struct ConstantValueChanged;

impl Spec for ConstantValueChanged {
    const ID: &'static str = "CONSTANT_VALUE_CHANGED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} changed its constant value";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        common(old, new)
            .into_iter()
            .filter(|(o, n)| {
                n.has("const") && matches!((&o.value, &n.value), (Some(a), Some(b)) if a != b)
            })
            .map(|(_, n)| n.hit(Vec::new()))
            .collect()
    }
}

struct ParameterChangedDefault;

impl Spec for ParameterChangedDefault {
    const ID: &'static str = "PARAMETER_CHANGED_DEFAULT";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} changed the default of parameter {param}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for p in &n.params {
                if let Some(op) = o.param(&p.name)
                    && let (Some(before), Some(after)) = (&op.default, &p.default)
                    && before != after
                {
                    out.push(n.hit(vec![("param", p.name.clone())]));
                }
            }
        }
        out
    }
}

struct ParameterBecameRequired;

impl Spec for ParameterBecameRequired {
    const ID: &'static str = "PARAMETER_BECAME_REQUIRED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} made the parameter {param} required";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for p in n.params.iter().filter(|p| !p.optional) {
                if o.param(&p.name).is_some_and(|op| op.optional) {
                    out.push(n.hit(vec![("param", p.name.clone())]));
                }
            }
        }
        out
    }
}

struct ParameterKindChanged;

impl Spec for ParameterKindChanged {
    const ID: &'static str = "PARAMETER_KIND_CHANGED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} changed the kind of parameter {param}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for p in &n.params {
                if let Some(op) = o.param(&p.name)
                    && op.kind != p.kind
                    && !is_by_ref(&op.kind)
                    && !is_by_ref(&p.kind)
                {
                    out.push(n.hit(vec![("param", p.name.clone())]));
                }
            }
        }
        out
    }
}

struct ParameterByReferenceChanged;

impl Spec for ParameterByReferenceChanged {
    const ID: &'static str = "PARAMETER_BY_REFERENCE_CHANGED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str = "{kind} {symbol} changed how it passes parameter {param}";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (o, n) in common(old, new) {
            for p in &n.params {
                if let Some(op) = o.param(&p.name)
                    && op.kind != p.kind
                    && (is_by_ref(&op.kind) || is_by_ref(&p.kind))
                {
                    out.push(n.hit(vec![("param", p.name.clone())]));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::load::load as load_snapshot;
    use crate::model::{
        Kind, Origin, ParamKind, Signature, Snapshot, Supertype, Symbol, TypeParam, TypeRef,
        Visibility as ModelVisibility,
    };
    use serde_json::json;

    const FIXTURE: &str =
        include_str!("../../../languages/dotnet/fixtures/snapshots/leakdemo-dotnet.json");

    const CLIENT: &str = "Demo.Lib.Client";
    const CTOR: &str = "Demo.Lib.Client#.ctor(Demo.Lib.ITransport)";
    const FETCH: &str = "Demo.Lib.Client#Fetch()";
    const WARM: &str = "Demo.Lib.Client#Warm()";
    const TRANSPORT: &str = "Demo.Lib.ITransport";
    const SEND: &str = "Demo.Lib.ITransport#Send()";
    const RESPONSE: &str = "Demo.Lib.Response";
    const PLUMBING: &str = "Demo.Lib.Internal.Plumbing";
    const CACHE: &str = "Demo.Lib.Internal.Cache";

    fn fixture() -> Snapshot {
        serde_json::from_str(FIXTURE).unwrap()
    }

    /// Loads both sides into one database and runs every .NET rule.
    fn run(old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
        let mut conn = Connection::open_in_memory().unwrap();
        let pair = SnapshotPair {
            old: load_snapshot(&mut conn, old).unwrap(),
            new: load_snapshot(&mut conn, new).unwrap(),
        };
        rules()
            .iter()
            .flat_map(|rule| rule.check(&conn, pair).unwrap())
            .collect()
    }

    /// The findings of one rule.
    fn of(id: &str, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
        run(old, new).into_iter().filter(|f| f.rule == id).collect()
    }

    fn sym<'a>(snap: &'a mut Snapshot, id: &str) -> &'a mut Symbol {
        snap.symbols.iter_mut().find(|s| s.id == id).unwrap()
    }

    fn without(snap: &Snapshot, id: &str) -> Snapshot {
        let mut out = snap.clone();
        out.symbols.retain(|s| s.id != id);
        assert_eq!(out.symbols.len() + 1, snap.symbols.len(), "{id} not found");
        out
    }

    fn copy_of(snap: &Snapshot, id: &str) -> Symbol {
        snap.symbols.iter().find(|s| s.id == id).unwrap().clone()
    }

    fn ty(text: &str) -> TypeRef {
        TypeRef {
            text: text.into(),
            origin: Origin::Internal,
            target: None,
            args: vec![],
            nullable: None,
        }
    }

    fn only_one(findings: &[Finding]) -> &Finding {
        assert_eq!(findings.len(), 1, "{findings:?}");
        &findings[0]
    }

    #[test]
    fn identical_snapshots_give_no_findings() {
        let snap = fixture();
        assert!(run(&snap, &snap).is_empty());
    }

    #[test]
    fn rules_run_in_the_documented_order() {
        let ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
        assert_eq!(
            ids,
            [
                "OBJECT_REMOVED",
                "PROTECTED_OBJECT_REMOVED",
                "VISIBILITY_NARROWED",
                "KIND_CHANGED",
                "REQUIRED_PARAMETER_ADDED",
                "SEALED_ADDED",
                "ABSTRACT_ADDED",
                "VIRTUAL_REMOVED",
                "STATIC_CHANGED",
                "INTERFACE_MEMBER_ADDED",
                "SETTER_REMOVED",
                "TYPE_CONSTRAINT_ADDED",
                "TYPE_CHANGED",
                "RETURN_TYPE_CHANGED",
                "PARAMETER_TYPE_CHANGED",
                "PARAMETER_REMOVED",
                "SUPERTYPES_CHANGED",
                "TYPE_PARAMETERS_CHANGED",
                "READONLY_ADDED",
                "CONSTANT_VALUE_CHANGED",
                "PARAMETER_CHANGED_DEFAULT",
                "PARAMETER_BECAME_REQUIRED",
                "PARAMETER_KIND_CHANGED",
                "PARAMETER_BY_REFERENCE_CHANGED",
            ]
        );
    }

    #[test]
    fn removing_a_public_method_gives_one_breaking_object_removed() {
        let old = fixture();
        let new = without(&old, FETCH);
        let finding = only_one(&of("OBJECT_REMOVED", &old, &new)).clone();
        assert_eq!(finding.severity, Severity::Breaking);
        assert_eq!(finding.symbol, FETCH);
        assert_eq!(
            finding.message,
            "public Method Demo.Lib.Client#Fetch() was removed"
        );
    }

    #[test]
    fn removing_hidden_or_internal_symbols_gives_no_object_removed() {
        let old = fixture();
        for id in [PLUMBING, WARM, CACHE] {
            let new = without(&old, id);
            assert!(of("OBJECT_REMOVED", &old, &new).is_empty(), "{id}");
        }
    }

    #[test]
    fn removing_a_protected_method_gives_protected_object_removed_only() {
        let mut old = fixture();
        sym(&mut old, FETCH).visibility = ModelVisibility::Protected;
        let new = without(&old, FETCH);
        let finding = only_one(&of("PROTECTED_OBJECT_REMOVED", &old, &new)).clone();
        assert_eq!(
            finding.message,
            "protected Method Demo.Lib.Client#Fetch() was removed"
        );
        assert!(of("OBJECT_REMOVED", &old, &new).is_empty());
    }

    #[test]
    fn narrowing_a_public_method_to_internal_is_visibility_narrowed() {
        let old = fixture();
        let mut new = fixture();
        sym(&mut new, FETCH).visibility = ModelVisibility::Internal;
        let finding = only_one(&of("VISIBILITY_NARROWED", &old, &new)).clone();
        assert_eq!(finding.severity, Severity::Breaking);
        assert_eq!(
            finding.message,
            "Method Demo.Lib.Client#Fetch() was narrowed to internal"
        );
    }

    #[test]
    fn changing_a_class_to_an_interface_is_kind_changed() {
        let old = fixture();
        let mut new = fixture();
        sym(&mut new, CLIENT).kind = crate::model::Kind::Interface;
        let finding = only_one(&of("KIND_CHANGED", &old, &new)).clone();
        assert_eq!(
            finding.message,
            "Class Demo.Lib.Client changed kind to Interface"
        );
    }

    #[test]
    fn adding_a_required_parameter_is_breaking() {
        let old = fixture();
        let mut new = fixture();
        let mut extra = sym(&mut new, CTOR).signature.clone().unwrap().params[0].clone();
        extra.name = "extra".into();
        extra.optional = false;
        sym(&mut new, CTOR)
            .signature
            .as_mut()
            .unwrap()
            .params
            .push(extra);
        let finding = only_one(&of("REQUIRED_PARAMETER_ADDED", &old, &new)).clone();
        assert_eq!(finding.severity, Severity::Breaking);
        assert_eq!(
            finding.message,
            "Constructor Demo.Lib.Client#.ctor(Demo.Lib.ITransport) gained the required parameter extra"
        );
    }

    #[test]
    fn adding_an_optional_parameter_is_not_breaking() {
        let old = fixture();
        let mut new = fixture();
        let mut extra = sym(&mut new, CTOR).signature.clone().unwrap().params[0].clone();
        extra.name = "extra".into();
        extra.optional = true;
        sym(&mut new, CTOR)
            .signature
            .as_mut()
            .unwrap()
            .params
            .push(extra);
        assert!(of("REQUIRED_PARAMETER_ADDED", &old, &new).is_empty());
    }

    #[test]
    fn adding_an_optional_parameter_to_a_method_removes_no_overload() {
        let old = fixture();
        let mut new = without(&old, CTOR);
        let mut ctor = copy_of(&old, CTOR);
        ctor.id = "Demo.Lib.Client#.ctor(Demo.Lib.ITransport,System.Boolean)".into();
        let mut extra = ctor.signature.clone().unwrap().params[0].clone();
        extra.name = "retry".into();
        extra.optional = true;
        ctor.signature.as_mut().unwrap().params.push(extra);
        new.symbols.push(ctor);
        assert!(of("OBJECT_REMOVED", &old, &new).is_empty());
    }

    #[test]
    fn adding_a_required_parameter_to_a_method_removes_the_old_overload() {
        let old = fixture();
        let mut new = without(&old, CTOR);
        let mut ctor = copy_of(&old, CTOR);
        ctor.id = "Demo.Lib.Client#.ctor(Demo.Lib.ITransport,System.Boolean)".into();
        let mut extra = ctor.signature.clone().unwrap().params[0].clone();
        extra.name = "retry".into();
        extra.optional = false;
        ctor.signature.as_mut().unwrap().params.push(extra);
        new.symbols.push(ctor);
        assert_eq!(of("OBJECT_REMOVED", &old, &new).len(), 1);
    }

    #[test]
    fn sealing_a_public_class_is_breaking() {
        let old = fixture();
        let mut new = fixture();
        sym(&mut new, CLIENT).modifiers.push("sealed".into());
        let finding = only_one(&of("SEALED_ADDED", &old, &new)).clone();
        assert_eq!(finding.severity, Severity::Breaking);
        assert_eq!(finding.message, "Class Demo.Lib.Client became sealed");
    }

    #[test]
    fn making_a_method_abstract_is_breaking() {
        let old = fixture();
        let mut new = fixture();
        sym(&mut new, FETCH).modifiers.push("abstract".into());
        only_one(&of("ABSTRACT_ADDED", &old, &new));
    }

    #[test]
    fn removing_virtual_is_breaking() {
        let mut old = fixture();
        sym(&mut old, FETCH).modifiers.push("virtual".into());
        let new = fixture();
        only_one(&of("VIRTUAL_REMOVED", &old, &new));
    }

    #[test]
    fn becoming_static_is_breaking() {
        let old = fixture();
        let mut new = fixture();
        sym(&mut new, FETCH).modifiers.push("static".into());
        only_one(&of("STATIC_CHANGED", &old, &new));
    }

    #[test]
    fn adding_an_abstract_member_to_an_interface_is_breaking() {
        let old = fixture();
        let mut new = fixture();
        let mut close = copy_of(&new, SEND);
        close.id = "Demo.Lib.ITransport#Close()".into();
        close.name = "Close".into();
        new.symbols.push(close);
        let finding = only_one(&of("INTERFACE_MEMBER_ADDED", &old, &new)).clone();
        assert_eq!(
            finding.message,
            "Method Demo.Lib.ITransport#Close() was added to a type that others implement or inherit"
        );
    }

    #[test]
    fn adding_a_static_member_to_an_interface_is_not_breaking() {
        let old = fixture();
        let mut new = fixture();
        let mut close = copy_of(&new, SEND);
        close.id = "Demo.Lib.ITransport#Close()".into();
        close.name = "Close".into();
        close.modifiers = vec!["static".into()];
        new.symbols.push(close);
        assert!(of("INTERFACE_MEMBER_ADDED", &old, &new).is_empty());
    }

    /// A property with a public setter, present on both sides.
    fn with_property(mut snap: Snapshot, setter: Value) -> Snapshot {
        let mut prop = copy_of(&snap, FETCH);
        prop.id = "Demo.Lib.Client#Name".into();
        prop.name = "Name".into();
        prop.kind = crate::model::Kind::Property;
        prop.signature = None;
        prop.ext.insert("setter".into(), setter);
        snap.symbols.push(prop);
        snap
    }

    #[test]
    fn removing_a_public_setter_is_breaking() {
        let old = with_property(fixture(), json!("public"));
        let new = with_property(fixture(), json!(null));
        let finding = only_one(&of("SETTER_REMOVED", &old, &new)).clone();
        assert_eq!(
            finding.message,
            "Property Demo.Lib.Client#Name lost its setter"
        );
    }

    #[test]
    fn a_private_setter_going_away_is_not_breaking() {
        let old = with_property(fixture(), json!("private"));
        let new = with_property(fixture(), json!(null));
        assert!(of("SETTER_REMOVED", &old, &new).is_empty());
    }

    #[test]
    fn adding_a_constraint_to_a_type_parameter_is_breaking() {
        let mut old = fixture();
        let mut new = fixture();
        let param = TypeParam {
            name: "T".into(),
            bounds: vec![],
            variance: None,
            default: None,
        };
        sym(&mut old, RESPONSE).type_params.push(param.clone());
        let mut constrained = param;
        constrained.bounds.push(ty(TRANSPORT));
        sym(&mut new, RESPONSE).type_params.push(constrained);
        let finding = only_one(&of("TYPE_CONSTRAINT_ADDED", &old, &new)).clone();
        assert_eq!(finding.severity, Severity::Breaking);
        assert_eq!(
            finding.message,
            "Class Demo.Lib.Response added a constraint to the type parameter T"
        );
    }

    #[test]
    fn changing_a_type_is_review() {
        let mut old = fixture();
        let mut new = fixture();
        sym(&mut old, FETCH).ty = Some(ty("int"));
        sym(&mut new, FETCH).ty = Some(ty("long"));
        let finding = only_one(&of("TYPE_CHANGED", &old, &new)).clone();
        assert_eq!(finding.severity, Severity::Review);
        assert_eq!(
            finding.message,
            "Method Demo.Lib.Client#Fetch() changed type from int to long"
        );
    }

    #[test]
    fn changing_a_return_type_is_review() {
        let old = fixture();
        let mut new = fixture();
        sym(&mut new, FETCH).signature.as_mut().unwrap().returns = Some(ty("Demo.Lib.Other"));
        let finding = only_one(&of("RETURN_TYPE_CHANGED", &old, &new)).clone();
        assert_eq!(finding.severity, Severity::Review);
    }

    #[test]
    fn changing_a_parameter_type_is_review() {
        let old = fixture();
        let mut new = fixture();
        sym(&mut new, CTOR).signature.as_mut().unwrap().params[0].ty = Some(ty("Demo.Lib.Other"));
        let finding = only_one(&of("PARAMETER_TYPE_CHANGED", &old, &new)).clone();
        assert_eq!(finding.severity, Severity::Review);
        assert_eq!(
            finding.message,
            "Constructor Demo.Lib.Client#.ctor(Demo.Lib.ITransport) changed the type of parameter transport from Demo.Lib.ITransport to Demo.Lib.Other"
        );
    }

    #[test]
    fn removing_a_parameter_is_review() {
        let old = fixture();
        let mut new = fixture();
        sym(&mut new, CTOR)
            .signature
            .as_mut()
            .unwrap()
            .params
            .clear();
        let finding = only_one(&of("PARAMETER_REMOVED", &old, &new)).clone();
        assert_eq!(finding.severity, Severity::Review);
        assert_eq!(
            finding.message,
            "Constructor Demo.Lib.Client#.ctor(Demo.Lib.ITransport) removed parameter transport"
        );
    }

    #[test]
    fn changing_base_types_is_review() {
        let old = fixture();
        let mut new = fixture();
        sym(&mut new, CLIENT).supertypes.push(Supertype {
            relation: "implements".into(),
            ty: ty(TRANSPORT),
        });
        only_one(&of("SUPERTYPES_CHANGED", &old, &new));
    }

    #[test]
    fn adding_a_type_parameter_is_review() {
        let old = fixture();
        let mut new = fixture();
        sym(&mut new, RESPONSE).type_params.push(TypeParam {
            name: "T".into(),
            bounds: vec![],
            variance: None,
            default: None,
        });
        let finding = only_one(&of("TYPE_PARAMETERS_CHANGED", &old, &new)).clone();
        assert_eq!(finding.severity, Severity::Review);
    }

    #[test]
    fn a_signature_added_to_a_symbol_without_one_is_not_a_return_change() {
        let old = fixture();
        let mut new = fixture();
        sym(&mut new, CLIENT).signature = Some(Signature {
            params: vec![],
            returns: Some(ty("Demo.Lib.Response")),
            throws: vec![],
        });
        assert!(of("RETURN_TYPE_CHANGED", &old, &new).is_empty());
    }

    /// The fixture with one extra public field named `LIMIT`, optionally `const` with a value.
    fn with_field(modifiers: &[&str], value: Option<&str>) -> Snapshot {
        let mut field = Symbol::new(format!("{CLIENT}#LIMIT"), Kind::Field, "LIMIT");
        field.visibility = ModelVisibility::Public;
        field.parent = Some(CLIENT.into());
        field.modifiers = modifiers.iter().map(|m| (*m).to_owned()).collect();
        field.value = value.map(str::to_owned);
        let mut snap = fixture();
        snap.symbols.push(field);
        snap
    }

    #[test]
    fn a_field_that_becomes_readonly_is_readonly_added() {
        let old = with_field(&[], None);
        let new = with_field(&["readonly"], None);
        assert_eq!(
            only_one(&of("READONLY_ADDED", &old, &new)).symbol,
            format!("{CLIENT}#LIMIT")
        );
        assert!(of("READONLY_ADDED", &new, &old).is_empty());
    }

    #[test]
    fn a_const_whose_value_changes_is_constant_value_changed() {
        let old = with_field(&["const"], Some("1"));
        let new = with_field(&["const"], Some("2"));
        assert_eq!(of("CONSTANT_VALUE_CHANGED", &old, &new).len(), 1);
        assert!(of("CONSTANT_VALUE_CHANGED", &old, &old).is_empty());
    }

    #[test]
    fn a_parameter_default_that_changes_is_changed_default() {
        let mut old = fixture();
        let mut new = fixture();
        for (snap, value) in [(&mut old, "1"), (&mut new, "2")] {
            let p = &mut sym(snap, CTOR).signature.as_mut().unwrap().params[0];
            p.optional = true;
            p.default = Some(value.into());
        }
        assert_eq!(of("PARAMETER_CHANGED_DEFAULT", &old, &new).len(), 1);
        assert!(of("PARAMETER_CHANGED_DEFAULT", &old, &old).is_empty());
    }

    #[test]
    fn an_optional_parameter_that_becomes_required_is_became_required() {
        let mut old = fixture();
        let p = &mut sym(&mut old, CTOR).signature.as_mut().unwrap().params[0];
        p.optional = true;
        let new = fixture();
        assert_eq!(of("PARAMETER_BECAME_REQUIRED", &old, &new).len(), 1);
        assert!(of("PARAMETER_BECAME_REQUIRED", &new, &old).is_empty());
    }

    #[test]
    fn a_parameter_that_becomes_variadic_is_kind_changed_and_by_ref_is_by_reference_changed() {
        let old = fixture();
        let mut variadic = fixture();
        sym(&mut variadic, CTOR).signature.as_mut().unwrap().params[0].kind = ParamKind::Variadic;
        assert_eq!(of("PARAMETER_KIND_CHANGED", &old, &variadic).len(), 1);
        assert!(of("PARAMETER_BY_REFERENCE_CHANGED", &old, &variadic).is_empty());

        let mut by_ref = fixture();
        sym(&mut by_ref, CTOR).signature.as_mut().unwrap().params[0].kind = ParamKind::ByRef;
        assert_eq!(of("PARAMETER_BY_REFERENCE_CHANGED", &old, &by_ref).len(), 1);
        assert!(of("PARAMETER_KIND_CHANGED", &old, &by_ref).is_empty());
    }
}
