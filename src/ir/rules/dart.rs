//! Dart breakage rules over the IR. Each rule owns one breaking kind listed in `languages/dart/rules/breaking.txt`, and the last two follow the Dart checks of the
//! former native diff engine that the Cozo rules did not cover: a writable field that becomes a read-only
//! property, and a member added to a type other code can implement.
//!
//! The facts are read with typed sea-query statements over the `ir_` tables, once per snapshot,
//! and the comparison runs in Rust. Type compatibility is the Cozo prelude (`tname`, `tnull`,
//! `subn`, `tok_in`, `tok_out`) with the former diff engine's decisions on top: records are breaking
//! whenever they change, `dynamic` is not graded on parameters or writable slots, and a change the
//! snapshot cannot decide (a type parameter, a function type, a name declared nowhere) is not
//! reported.

use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use crate::ir::schema::{
    IrModifier, IrParam, IrRelation, IrSignature, IrSymbol, IrType, symbols_of,
};
use crate::ir::vocab::{SymbolKind, Visibility};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Order, Query, SelectStatement};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// One Dart rule: its id, its message template and the check over the loaded facts.
#[derive(Clone, Copy)]
pub struct DartRule {
    id: &'static str,
    message: &'static str,
    check: fn(&Facts) -> Vec<Hit>,
}

impl Rule for DartRule {
    fn id(&self) -> &'static str {
        self.id
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        self.message
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let mut hits = (self.check)(&facts);
        hits.sort();
        hits.dedup();
        Ok(hits
            .into_iter()
            .map(|h| Finding {
                rule: self.id,
                severity: Severity::Breaking,
                message: render(
                    self.message,
                    &[
                        ("kind", &h.kind),
                        ("symbol", &h.symbol),
                        ("detail", &h.detail),
                    ],
                ),
                symbol: h.symbol,
                file: h.file,
                line: h.line,
            })
            .collect())
    }
}

/// The Dart rules, in the order `ir check` runs them.
pub fn rules() -> Vec<Box<dyn Rule>> {
    RULES
        .iter()
        .map(|r| Box::new(*r) as Box<dyn Rule>)
        .collect()
}

const RULES: [DartRule; 21] = [
    DartRule {
        id: "OBJECT_REMOVED",
        message: "public {kind} {symbol} was removed",
        check: object_removed,
    },
    DartRule {
        id: "SUPERTYPE_REMOVED",
        message: "public {symbol} no longer has the supertype {detail}",
        check: supertype_removed,
    },
    DartRule {
        id: "PARAMETER_REMOVED",
        message: "public {symbol} no longer has the parameter {detail}",
        check: parameter_removed,
    },
    DartRule {
        id: "PARAMETER_ADDED_REQUIRED",
        message: "public {symbol} gained the required parameter {detail}",
        check: parameter_added_required,
    },
    DartRule {
        id: "PARAMETER_CHANGED_REQUIRED",
        message: "public {symbol} made the parameter {detail} required",
        check: parameter_changed_required,
    },
    DartRule {
        id: "PARAMETER_CHANGED_KIND",
        message: "public {symbol} changed the kind of parameter {detail}",
        check: parameter_changed_kind,
    },
    DartRule {
        id: "PARAMETER_REORDERED",
        message: "public {symbol} reordered the positional parameter {detail}",
        check: parameter_reordered,
    },
    DartRule {
        id: "PARAMETER_CHANGED_TYPE",
        message: "public {symbol} changed the type of parameter {detail}",
        check: parameter_changed_type,
    },
    DartRule {
        id: "RETURN_CHANGED_TYPE",
        message: "public {symbol} changed its return type {detail}",
        check: return_changed_type,
    },
    DartRule {
        id: "FIELD_CHANGED_TYPE",
        message: "public {symbol} changed its type {detail}",
        check: field_changed_type,
    },
    DartRule {
        id: "FIELD_BECAME_FINAL",
        message: "public {symbol} became final",
        check: field_became_final,
    },
    DartRule {
        id: "MEMBER_BECAME_STATIC",
        message: "public {symbol} became static ({detail})",
        check: member_became_static,
    },
    DartRule {
        id: "MEMBER_BECAME_INSTANCE",
        message: "public {symbol} became an instance member ({detail})",
        check: member_became_instance,
    },
    DartRule {
        id: "CLASS_BECAME_ABSTRACT",
        message: "public {symbol} became abstract",
        check: class_became_abstract,
    },
    DartRule {
        id: "FIELD_BECAME_PROPERTY",
        message: "public field {symbol} became a read-only property",
        check: field_became_property,
    },
    DartRule {
        id: "MEMBER_ADDED_TO_IMPLEMENTABLE",
        message: "public {symbol} was added to a type that others can implement",
        check: member_added_to_implementable,
    },
    DartRule {
        id: "CLASS_BECAME_FINAL",
        message: "public {symbol} became final",
        check: class_became_final,
    },
    DartRule {
        id: "OBJECT_CHANGED_KIND",
        message: "public {symbol} changed kind to {detail}",
        check: object_changed_kind,
    },
    DartRule {
        id: "VISIBILITY_NARROWED",
        message: "public {symbol} was narrowed to {detail}",
        check: visibility_narrowed,
    },
    DartRule {
        id: "CONSTANT_VALUE_CHANGED",
        message: "public {symbol} changed its constant value",
        check: constant_value_changed,
    },
    DartRule {
        id: "PARAMETER_CHANGED_DEFAULT",
        message: "public {symbol} changed the default of parameter {detail}",
        check: parameter_changed_default,
    },
];

/// One finding before it is rendered. `kind` fills `{kind}`, `detail` fills `{detail}`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hit {
    symbol: String,
    kind: String,
    detail: String,
    file: Option<String>,
    line: Option<i64>,
}

// ---------------------------------------------------------------------------------------------
// Facts
// ---------------------------------------------------------------------------------------------

/// A symbol of one snapshot, keyed by its qualified name.
struct Sym {
    kind: Option<SymbolKind>,
    /// The kind as text: the normalised word, or the raw one when it has no normalised word.
    kind_word: String,
    name: String,
    visibility: Option<Visibility>,
    internal: bool,
    parent: Option<String>,
    file: Option<String>,
    line: Option<i64>,
}

/// A parameter of a callable, with its written type (empty when the snapshot has none).
#[derive(Clone)]
struct Param {
    pos: i64,
    name: String,
    /// The raw parameter kind: `positional` or `keyword_only` for Dart.
    kind: String,
    ty: String,
    optional: bool,
    /// The written default value, empty when there is none.
    default: String,
}

/// One snapshot's Dart facts, keyed by qualified name.
#[derive(Default)]
struct Side {
    syms: BTreeMap<String, Sym>,
    /// Public symbols whose ancestors are all public.
    pubsym: BTreeSet<String>,
    params: BTreeMap<String, Vec<Param>>,
    /// Written return type of callables that have one.
    returns: BTreeMap<String, String>,
    /// Written type of non-callable symbols (fields, properties, constants) and their value.
    attrs: BTreeMap<String, String>,
    /// Written value of symbols that carry one (constants).
    values: BTreeMap<String, String>,
    /// Written supertypes in declaration order.
    supers: BTreeMap<String, Vec<String>>,
    /// Raw modifier words as the snapshot spells them (`static`, `final`, `const`, `set`, ...).
    mods: BTreeMap<String, BTreeSet<String>>,
}

/// The class hierarchy and the name facts of both snapshots (the Cozo `tname`, `subn`, `names`).
struct Hier {
    edges: BTreeMap<String, BTreeSet<String>>,
    names: BTreeSet<String>,
    known: BTreeSet<String>,
}

/// Everything the rules read, for the two sides of one comparison.
pub struct Facts {
    old: Side,
    new: Side,
    hier: Hier,
}

const CORE_NAMES: [&str; 16] = [
    "int", "double", "num", "String", "bool", "Null", "Object", "dynamic", "void", "Never", "List",
    "Set", "Map", "Iterable", "Future", "Stream",
];

/// The `ir_symbol` ids of one snapshot, as a subquery.
fn snapshot_symbol_ids(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column(IrSymbol::Id)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot));
    q
}

fn type_texts(conn: &Connection) -> Result<HashMap<i64, String>> {
    let mut q = Query::select();
    q.columns([IrType::Id, IrType::Text]).from(IrType::Table);
    let rows = db::fetch(conn, &q, |row| {
        Ok((row.get::<_, i64>("id")?, row.get::<_, String>("text")?))
    })?;
    Ok(rows.into_iter().collect())
}

impl Facts {
    fn load(conn: &Connection, pair: SnapshotPair) -> Result<Self> {
        let types = type_texts(conn)?;
        let old = Side::load(conn, pair.old, &types)?;
        let new = Side::load(conn, pair.new, &types)?;
        let hier = Hier::new(&[&old, &new]);
        Ok(Facts { old, new, hier })
    }

    /// Qualified names that are public on both sides.
    fn both(&self) -> Vec<&String> {
        self.old
            .pubsym
            .iter()
            .filter(|q| self.new.pubsym.contains(*q))
            .collect()
    }
}

impl Side {
    fn load(conn: &Connection, snapshot: i64, types: &HashMap<i64, String>) -> Result<Self> {
        let rows = symbols_of(conn, snapshot)?;
        let qname: HashMap<i64, String> = rows
            .iter()
            .map(|r| (r.id, r.qualified_name.clone()))
            .collect();

        // Public with every ancestor public: a fixpoint over the parent links.
        let mut public_ids: HashSet<i64> = HashSet::new();
        let mut changed = true;
        while changed {
            changed = false;
            for r in &rows {
                if r.visibility != Some(Visibility::Public) || public_ids.contains(&r.id) {
                    continue;
                }
                let ancestors_public = match r.parent_id {
                    None => true,
                    Some(p) => public_ids.contains(&p),
                };
                if ancestors_public {
                    public_ids.insert(r.id);
                    changed = true;
                }
            }
        }

        let mut side = Side::default();
        for r in &rows {
            side.syms.insert(
                r.qualified_name.clone(),
                Sym {
                    kind: r.kind,
                    kind_word: r
                        .kind
                        .map(|k| k.as_str().to_string())
                        .unwrap_or_else(|| r.source_kind.clone()),
                    name: r.name.clone(),
                    visibility: r.visibility,
                    internal: r.internal,
                    parent: r.parent_id.and_then(|p| qname.get(&p).cloned()),
                    file: r.file.clone(),
                    line: r.line,
                },
            );
            if public_ids.contains(&r.id) {
                side.pubsym.insert(r.qualified_name.clone());
            }
            if let Some(value) = &r.value {
                side.values.insert(r.qualified_name.clone(), value.clone());
            }
        }

        // Callables: signature rows, then their parameters and return types.
        let mut sigs = Query::select();
        sigs.columns([IrSignature::SymbolId, IrSignature::ReturnsTypeId])
            .from(IrSignature::Table)
            .and_where(Expr::col(IrSignature::SymbolId).in_subquery(snapshot_symbol_ids(snapshot)));
        let sig_rows = db::fetch(conn, &sigs, |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                row.get::<_, Option<i64>>("returns_type_id")?,
            ))
        })?;
        let callables: HashSet<i64> = sig_rows.iter().map(|(id, _)| *id).collect();
        for (id, returns) in &sig_rows {
            if let (Some(q), Some(t)) = (qname.get(id), returns.and_then(|t| types.get(&t))) {
                side.returns.insert(q.clone(), t.clone());
            }
        }

        let mut params = Query::select();
        params
            .columns([
                IrParam::SymbolId,
                IrParam::Position,
                IrParam::Name,
                IrParam::SourceKind,
                IrParam::TypeId,
                IrParam::Optional,
                IrParam::DefaultText,
            ])
            .from(IrParam::Table)
            .and_where(Expr::col(IrParam::SymbolId).in_subquery(snapshot_symbol_ids(snapshot)))
            .order_by(IrParam::SymbolId, Order::Asc)
            .order_by(IrParam::Position, Order::Asc);
        let param_rows = db::fetch(conn, &params, |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                Param {
                    pos: row.get("position")?,
                    name: row.get("name")?,
                    kind: row.get("source_kind")?,
                    ty: row
                        .get::<_, Option<i64>>("type_id")?
                        .and_then(|t| types.get(&t).cloned())
                        .unwrap_or_default(),
                    optional: row.get("optional")?,
                    default: row
                        .get::<_, Option<String>>("default_text")?
                        .unwrap_or_default(),
                },
            ))
        })?;
        for (id, p) in param_rows {
            if let Some(q) = qname.get(&id) {
                side.params.entry(q.clone()).or_default().push(p);
            }
        }

        // Non-callable symbols that carry a type or a value are attributes.
        for r in &rows {
            if callables.contains(&r.id) || (r.type_id.is_none() && r.value.is_none()) {
                continue;
            }
            let ty = r
                .type_id
                .and_then(|t| types.get(&t).cloned())
                .unwrap_or_default();
            side.attrs.insert(r.qualified_name.clone(), ty);
        }

        let mut relations = Query::select();
        relations
            .columns([
                IrRelation::SymbolId,
                IrRelation::Position,
                IrRelation::TypeId,
            ])
            .from(IrRelation::Table)
            .and_where(Expr::col(IrRelation::SymbolId).in_subquery(snapshot_symbol_ids(snapshot)))
            .order_by(IrRelation::SymbolId, Order::Asc)
            .order_by(IrRelation::Position, Order::Asc);
        let relation_rows = db::fetch(conn, &relations, |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                row.get::<_, i64>("type_id")?,
            ))
        })?;
        for (id, t) in relation_rows {
            if let (Some(q), Some(text)) = (qname.get(&id), types.get(&t)) {
                side.supers.entry(q.clone()).or_default().push(text.clone());
            }
        }

        let mut modifiers = Query::select();
        modifiers
            .columns([IrModifier::SymbolId, IrModifier::SourceKeyword])
            .from(IrModifier::Table)
            .and_where(Expr::col(IrModifier::SymbolId).in_subquery(snapshot_symbol_ids(snapshot)));
        let modifier_rows = db::fetch(conn, &modifiers, |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                row.get::<_, String>("source_keyword")?,
            ))
        })?;
        for (id, word) in modifier_rows {
            if let Some(q) = qname.get(&id) {
                side.mods.entry(q.clone()).or_default().insert(word);
            }
        }
        Ok(side)
    }

    fn has_mod(&self, q: &str, word: &str) -> bool {
        self.mods.get(q).is_some_and(|m| m.contains(word))
    }

    fn params_of(&self, q: &str) -> &[Param] {
        self.params.get(q).map(Vec::as_slice).unwrap_or(&[])
    }

    /// A getter or read-only property, or a field that is final or const. Writers cannot use it.
    fn is_read_only(&self, q: &str) -> bool {
        match self.syms.get(q).and_then(|s| s.kind) {
            Some(SymbolKind::Property) => !self.has_mod(q, "set"),
            _ => self.has_mod(q, "final") || self.has_mod(q, "const"),
        }
    }
}

impl Hier {
    fn new(sides: &[&Side]) -> Self {
        let mut edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut names = BTreeSet::new();
        let mut known: BTreeSet<String> = CORE_NAMES.iter().map(|s| s.to_string()).collect();
        for side in sides {
            for (q, texts) in &side.supers {
                let Some(sub) = side.syms.get(q) else {
                    continue;
                };
                for text in texts {
                    edges
                        .entry(sub.name.clone())
                        .or_default()
                        .insert(tname(text));
                }
            }
            for texts in side
                .params
                .values()
                .flatten()
                .map(|p| p.ty.as_str())
                .chain(side.returns.values().map(String::as_str))
                .chain(side.attrs.values().map(String::as_str))
                .chain(side.supers.values().flatten().map(String::as_str))
            {
                names.insert(tname(texts));
            }
            for s in side.syms.values() {
                let class_like = matches!(
                    s.kind,
                    Some(
                        SymbolKind::Class
                            | SymbolKind::Interface
                            | SymbolKind::Mixin
                            | SymbolKind::Enum
                    )
                );
                if class_like && s.parent.is_none() {
                    known.insert(s.name.clone());
                }
            }
        }
        Hier {
            edges,
            names,
            known,
        }
    }

    /// Transitive `subn`: declared supertypes plus the builtin ladder, and every other name
    /// below `Object` and `dynamic`.
    fn is_subn(&self, a: &str, b: &str) -> bool {
        if a != "dynamic" && self.names.contains(a) && (b == "dynamic" || b == "Object") {
            return true;
        }
        let mut seen = BTreeSet::new();
        let mut stack = self.direct_supers(a);
        while let Some(x) = stack.pop() {
            if x == b {
                return true;
            }
            if seen.insert(x.clone()) {
                stack.extend(self.direct_supers(&x));
            }
        }
        false
    }

    fn direct_supers(&self, a: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .edges
            .get(a)
            .map(|s| s.iter().cloned().collect())
            .unwrap_or_default();
        let builtin = match a {
            "int" | "double" => Some("num"),
            "List" | "Set" => Some("Iterable"),
            _ => None,
        };
        out.extend(builtin.map(str::to_string));
        out
    }
}

// ---------------------------------------------------------------------------------------------
// Type relations (the Cozo prelude)
// ---------------------------------------------------------------------------------------------

/// The simple name of a written type: without a trailing `?` and without generic arguments.
fn tname(text: &str) -> String {
    let unmarked = text.strip_suffix('?').unwrap_or(text);
    unmarked.split('<').next().unwrap_or(unmarked).to_string()
}

/// A type text that admits null: a trailing `?`, `dynamic` or `Null`.
fn tnull(text: &str) -> bool {
    text.ends_with('?') || text == "dynamic" || text == "Null"
}

fn is_record(text: &str) -> bool {
    text.trim_start().starts_with('(')
}

fn is_dynamic(text: &str) -> bool {
    text.contains("dynamic")
}

/// A value of type `ot` may be passed where `nt` is expected (a parameter, or a field written to).
fn ok_in(h: &Hier, ot: &str, nt: &str) -> bool {
    let (on, nn) = (tname(ot), tname(nt));
    if nn == "dynamic" {
        return true;
    }
    if ot == "dynamic" && nt == "Object?" {
        return true;
    }
    if tnull(ot) && !tnull(nt) {
        return false;
    }
    on == nn || h.is_subn(&on, &nn)
}

/// A value read where `ot` was declared is still accepted as `nt` (a return, or a field read).
fn ok_out(h: &Hier, ot: &str, nt: &str) -> bool {
    let (on, nn) = (tname(ot), tname(nt));
    if on == "dynamic" && nn != "dynamic" {
        return true;
    }
    if tnull(nt) && !tnull(ot) {
        return false;
    }
    on == nn || h.is_subn(&nn, &on)
}

/// True when the snapshot cannot settle the change: a function type, or a name that is neither
/// a builtin nor a class declared in either snapshot (a type parameter, an external type).
fn undecided(h: &Hier, ot: &str, nt: &str) -> bool {
    if [ot, nt]
        .iter()
        .any(|t| t.contains("Function") || t.contains("->"))
    {
        return true;
    }
    let (a, b) = (tname(ot), tname(nt));
    a != b && !(h.known.contains(&a) && h.known.contains(&b))
}

fn sym_hit(sym: &Sym, q: &str, detail: impl Into<String>) -> Hit {
    Hit {
        symbol: q.to_string(),
        kind: sym.kind_word.clone(),
        detail: detail.into(),
        file: sym.file.clone(),
        line: sym.line,
    }
}

/// A hit on the new side of a symbol that exists in both snapshots.
fn at_new(f: &Facts, q: &str, detail: impl Into<String>) -> Hit {
    sym_hit(&f.new.syms[q], q, detail)
}

/// Grades a return or a read-only attribute: records are breaking; otherwise the value must
/// still be accepted by the readers.
fn grade_read(f: &Facts, q: &str, ot: &str, nt: &str, detail: &str, out: &mut Vec<Hit>) {
    if is_record(ot) || is_record(nt) {
        out.push(at_new(f, q, detail));
    } else if !undecided(&f.hier, ot, nt) && !ok_out(&f.hier, ot, nt) {
        out.push(at_new(f, q, detail));
    }
}

// ---------------------------------------------------------------------------------------------
// Rules
// ---------------------------------------------------------------------------------------------

/// Members Object already declares: removing an override leaves the inherited member in place.
const OBJECT_MEMBERS: [&str; 5] = ["toString", "hashCode", "==", "runtimeType", "noSuchMethod"];

/// Public symbols of the old snapshot that the new one no longer has by qualified name. An enum's
/// constructors do not count, because an enum cannot be constructed outside its library.
fn object_removed(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in &f.old.pubsym {
        let s = &f.old.syms[q];
        if f.new.syms.contains_key(q) || OBJECT_MEMBERS.contains(&s.name.as_str()) {
            continue;
        }
        let enum_ctor = s.kind == Some(SymbolKind::Constructor)
            && s.parent
                .as_ref()
                .and_then(|p| f.old.syms.get(p))
                .is_some_and(|p| p.kind == Some(SymbolKind::Enum));
        if !enum_ctor {
            out.push(sym_hit(s, q, ""));
        }
    }
    out
}

/// A supertype the old snapshot declares is no longer declared (matched by written text).
fn supertype_removed(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        let new_supers = f.new.supers.get(q).map(Vec::as_slice).unwrap_or(&[]);
        for t in f.old.supers.get(q).into_iter().flatten() {
            if !new_supers.contains(t) {
                out.push(at_new(f, q, t.as_str()));
            }
        }
    }
    out
}

/// A parameter is still present when the new signature has one with its name or at its position.
fn parameter_removed(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        let new = f.new.params_of(q);
        for p in f.old.params_of(q) {
            if !new.iter().any(|x| x.name == p.name) && !new.iter().any(|x| x.pos == p.pos) {
                out.push(at_new(f, q, p.name.as_str()));
            }
        }
    }
    out
}

/// A new required parameter that no old parameter has by name.
fn parameter_added_required(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        let old = f.old.params_of(q);
        for p in f.new.params_of(q) {
            if !p.optional && !old.iter().any(|x| x.name == p.name) {
                out.push(at_new(f, q, p.name.as_str()));
            }
        }
    }
    out
}

/// An optional parameter that becomes required at the same position and name.
fn parameter_changed_required(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        for o in f.old.params_of(q) {
            for n in f.new.params_of(q) {
                if o.pos == n.pos && o.name == n.name && o.optional && !n.optional {
                    out.push(at_new(f, q, n.name.as_str()));
                }
            }
        }
    }
    out
}

/// Positional and named status changes at the same position and name.
fn parameter_changed_kind(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        for o in f.old.params_of(q) {
            for n in f.new.params_of(q) {
                if o.pos == n.pos && o.name == n.name && o.kind != n.kind {
                    let detail = format!("{}: {} -> {}", n.name, o.kind, n.kind);
                    out.push(at_new(f, q, detail));
                }
            }
        }
    }
    out
}

/// A positional parameter that keeps its name at another position.
fn parameter_reordered(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        for o in f.old.params_of(q).iter().filter(|p| p.kind == "positional") {
            for n in f.new.params_of(q) {
                if n.kind == "positional" && n.name == o.name && n.pos != o.pos {
                    out.push(at_new(f, q, o.name.as_str()));
                }
            }
        }
    }
    out
}

/// A parameter whose written type changes, matched by name or by a shared positional slot. A
/// parameter with `dynamic` on either side is not graded, as the former diff engine did.
fn parameter_changed_type(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        for o in f.old.params_of(q) {
            for n in f.new.params_of(q) {
                let by_name = o.name == n.name;
                let by_position =
                    o.pos == n.pos && o.kind == "positional" && n.kind == "positional";
                if !(by_name || by_position) || o.ty == n.ty {
                    continue;
                }
                let (ot, nt) = (o.ty.as_str(), n.ty.as_str());
                if is_dynamic(ot) || is_dynamic(nt) {
                    continue;
                }
                let detail = format!("{}: {} -> {}", o.name, ot, nt);
                if is_record(ot) || is_record(nt) {
                    out.push(at_new(f, q, detail));
                } else if !undecided(&f.hier, ot, nt) && !ok_in(&f.hier, ot, nt) {
                    out.push(at_new(f, q, detail));
                }
            }
        }
    }
    out
}

/// A return type that is no longer accepted by the callers that read the old one.
fn return_changed_type(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        if let (Some(ot), Some(nt)) = (f.old.returns.get(q), f.new.returns.get(q)) {
            if ot != nt {
                let detail = format!("{ot} -> {nt}");
                grade_read(f, q, ot, nt, &detail, &mut out);
            }
        }
    }
    out
}

/// An attribute whose type changes. A writable slot is read and written, so both directions must
/// hold; a read-only property only needs the readers to accept the value.
fn field_changed_type(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        let (Some(ot), Some(nt)) = (f.old.attrs.get(q), f.new.attrs.get(q)) else {
            continue;
        };
        if ot == nt {
            continue;
        }
        let detail = format!("{ot} -> {nt}");
        if f.new.is_read_only(q) {
            grade_read(f, q, ot, nt, &detail, &mut out);
            continue;
        }
        if is_record(ot) || is_record(nt) {
            out.push(at_new(f, q, detail));
        } else if !is_dynamic(ot)
            && !is_dynamic(nt)
            && !undecided(&f.hier, ot, nt)
            && !(ok_in(&f.hier, ot, nt) && ok_out(&f.hier, ot, nt))
        {
            out.push(at_new(f, q, detail));
        }
    }
    out
}

/// A public field gains `final`, so the code that assigns to it stops compiling.
fn field_became_final(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| {
            f.new.syms[*q].kind == Some(SymbolKind::Field)
                && f.new.has_mod(q, "final")
                && !f.old.has_mod(q, "final")
        })
        .map(|q| at_new(f, q, "final"))
        .collect()
}

/// An instance member becomes static, so `obj.member` stops compiling.
fn member_became_static(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| f.new.has_mod(q, "static") && !f.old.has_mod(q, "static"))
        .map(|q| at_new(f, q, "instance -> static"))
        .collect()
}

/// A static member becomes an instance member, so `Type.member` stops compiling.
fn member_became_instance(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| f.old.has_mod(q, "static") && !f.new.has_mod(q, "static"))
        .map(|q| at_new(f, q, "static -> instance"))
        .collect()
}

/// A class becomes abstract, so `ClassName()` stops compiling for code that constructs it.
fn class_became_abstract(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| {
            f.new.syms[*q].kind == Some(SymbolKind::Class)
                && f.new.has_mod(q, "abstract")
                && !f.old.has_mod(q, "abstract")
        })
        .map(|q| at_new(f, q, "abstract"))
        .collect()
}

/// A writable field becomes a getter-only property: code that assigns to it stops compiling. A
/// setter declared next to the getter (its own `name=` symbol) keeps the property writable.
fn field_became_property(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| {
            f.old.syms[*q].kind == Some(SymbolKind::Field)
                && f.new.syms[*q].kind == Some(SymbolKind::Property)
                && !f.old.has_mod(q, "final")
                && !f.old.has_mod(q, "const")
                && !f.new.has_mod(q, "set")
                && !f.new.syms.contains_key(&format!("{q}="))
        })
        .map(|q| at_new(f, q, "field -> read-only property"))
        .collect()
}

/// A public instance member added to an abstract class or an interface that others can implement
/// (not final, sealed or base): every implementer must now provide it.
fn member_added_to_implementable(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for (q, n) in &f.new.syms {
        if f.old.syms.contains_key(q) {
            continue;
        }
        let Some(parent_q) = n.parent.as_ref() else {
            continue;
        };
        let Some(parent) = f.new.syms.get(parent_q) else {
            continue;
        };
        let parent_is_abstract = parent.kind == Some(SymbolKind::Interface)
            || f.new.has_mod(parent_q, "abstract")
            || f.new.has_mod(parent_q, "interface");
        let implementable = matches!(
            parent.kind,
            Some(SymbolKind::Class | SymbolKind::Interface | SymbolKind::Mixin)
        ) && parent_is_abstract
            && !["final", "sealed", "base"]
                .iter()
                .any(|m| f.new.has_mod(parent_q, m))
            && parent.visibility == Some(Visibility::Public)
            && !parent.internal
            && n.visibility == Some(Visibility::Public)
            && !n.internal
            && !["static", "const"].iter().any(|m| f.new.has_mod(q, m))
            && matches!(
                n.kind,
                Some(SymbolKind::Method | SymbolKind::Property | SymbolKind::Field)
            );
        if implementable {
            out.push(sym_hit(n, q, ""));
        }
    }
    out
}

/// A public class gains `final`, so code outside its library can no longer extend or implement it.
fn class_became_final(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| {
            f.new.syms[*q].kind == Some(SymbolKind::Class)
                && f.new.has_mod(q, "final")
                && !f.old.has_mod(q, "final")
        })
        .map(|q| at_new(f, q, "final"))
        .collect()
}

/// A type changes between class, mixin, enum and extension under the same name, so code written
/// for the old kind stops compiling.
fn object_changed_kind(f: &Facts) -> Vec<Hit> {
    let is_type = |k: Option<SymbolKind>| {
        matches!(
            k,
            Some(SymbolKind::Class | SymbolKind::Mixin | SymbolKind::Enum | SymbolKind::Extension)
        )
    };
    f.both()
        .into_iter()
        .filter(|q| {
            let (old, new) = (f.old.syms[*q].kind, f.new.syms[*q].kind);
            is_type(old) && is_type(new) && old != new
        })
        .map(|q| {
            let word = f.new.syms[q].kind_word.clone();
            at_new(f, q, word)
        })
        .collect()
}

/// A public symbol keeps its name but is no longer public (Dart privacy is the leading underscore).
/// Starts from the old public set: `both()` only holds symbols public on both sides, so it would
/// never see a symbol that became private.
fn visibility_narrowed(f: &Facts) -> Vec<Hit> {
    f.old
        .pubsym
        .iter()
        .filter_map(|q| {
            let after = f.new.syms.get(q)?.visibility?;
            (after != Visibility::Public).then(|| at_new(f, q, after.as_str().to_owned()))
        })
        .collect()
}

/// A constant whose written value changes: code compiled against the old value now gets another one.
fn constant_value_changed(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| {
            let constant =
                f.new.has_mod(q, "const") || f.new.syms[*q].kind == Some(SymbolKind::Constant);
            constant
                && matches!(
                    (f.old.values.get(*q), f.new.values.get(*q)),
                    (Some(o), Some(n)) if o != n
                )
        })
        .map(|q| at_new(f, q, "value"))
        .collect()
}

/// An optional parameter that keeps its name and had a default gets a different default.
fn parameter_changed_default(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        for o in f.old.params_of(q) {
            for n in f.new.params_of(q) {
                if o.name == n.name
                    && !o.default.is_empty()
                    && !n.default.is_empty()
                    && o.default != n.default
                {
                    out.push(at_new(f, q, n.name.as_str()));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::load::load;
    use crate::model::{
        Kind, Param as ModelParam, ParamKind, Signature, Snapshot, SourceInfo, Supertype, Symbol,
        TypeRef, Visibility as ModelVisibility,
    };

    fn snapshot(symbols: Vec<Symbol>) -> Snapshot {
        Snapshot {
            schema_version: crate::model::SCHEMA_VERSION,
            language: "dart".into(),
            package: "pkg".into(),
            source: SourceInfo {
                tool: "test".into(),
                tool_version: None,
                format_version: None,
            },
            symbols,
            unresolved: vec![],
        }
    }

    /// Loads both sides into one database and runs one rule over them.
    fn run(rule: &DartRule, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
        let mut conn = Connection::open_in_memory().unwrap();
        let old_id = load(&mut conn, old).unwrap();
        let new_id = load(&mut conn, new).unwrap();
        rule.check(
            &conn,
            SnapshotPair {
                old: old_id,
                new: new_id,
            },
        )
        .unwrap()
    }

    fn rule(id: &str) -> DartRule {
        *RULES.iter().find(|r| r.id == id).unwrap()
    }

    fn class(name: &str) -> Symbol {
        public(Symbol::new(format!("pkg.{name}"), Kind::Class, name))
    }

    fn public(mut s: Symbol) -> Symbol {
        s.visibility = ModelVisibility::Public;
        s
    }

    fn member(class: &str, name: &str, kind: Kind, ty: Option<&str>) -> Symbol {
        let mut s = public(Symbol::new(format!("pkg.{class}.{name}"), kind, name));
        s.parent = Some(format!("pkg.{class}"));
        s.ty = ty.map(TypeRef::text);
        s
    }

    fn method(
        class: &str,
        name: &str,
        params: &[(&str, &str, bool)],
        returns: Option<&str>,
    ) -> Symbol {
        let mut s = member(class, name, Kind::Method, None);
        s.signature = Some(Signature {
            params: params
                .iter()
                .map(|(n, t, optional)| param(n, t, *optional, ParamKind::Positional))
                .collect(),
            returns: returns.map(TypeRef::text),
            throws: vec![],
        });
        s
    }

    fn param(name: &str, ty: &str, optional: bool, kind: ParamKind) -> ModelParam {
        ModelParam {
            name: name.into(),
            kind,
            ty: Some(TypeRef::text(ty)),
            optional,
            default: None,
        }
    }

    fn with_modifiers(mut s: Symbol, words: &[&str]) -> Symbol {
        s.modifiers = words.iter().map(|w| w.to_string()).collect();
        s
    }

    fn with_supers(mut s: Symbol, supers: &[&str]) -> Symbol {
        s.supertypes = supers
            .iter()
            .map(|t| Supertype {
                relation: "extends".into(),
                ty: TypeRef::text(*t),
            })
            .collect();
        s
    }

    #[test]
    fn the_registry_lists_every_dart_rule_once() {
        let ids: Vec<&str> = RULES.iter().map(|r| r.id).collect();
        let unique: BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(unique.len(), ids.len());
        assert_eq!(rules().len(), RULES.len());
    }

    #[test]
    fn removing_a_public_method_is_object_removed() {
        let old = snapshot(vec![class("C"), method("C", "run", &[], None)]);
        let new = snapshot(vec![class("C")]);
        let findings = run(&rule("OBJECT_REMOVED"), &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "pkg.C.run");
        assert_eq!(findings[0].message, "public Method pkg.C.run was removed");
    }

    #[test]
    fn removing_an_enum_constructor_or_an_object_member_is_not_object_removed() {
        let en = public(Symbol::new("pkg.E", Kind::Enum, "E"));
        let ctor = member("E", "E", Kind::Constructor, None);
        let to_string = member("C", "toString", Kind::Method, None);
        let old = snapshot(vec![en, ctor, class("C"), to_string]);
        let new = snapshot(vec![class("E"), class("C")]);
        assert!(run(&rule("OBJECT_REMOVED"), &old, &new).is_empty());
    }

    #[test]
    fn removing_a_supertype_is_supertype_removed() {
        let old = snapshot(vec![with_supers(class("C"), &["Base"]), class("Base")]);
        let new = snapshot(vec![class("C"), class("Base")]);
        let findings = run(&rule("SUPERTYPE_REMOVED"), &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public pkg.C no longer has the supertype Base"
        );
    }

    #[test]
    fn removing_a_parameter_is_parameter_removed() {
        let old = snapshot(vec![
            class("C"),
            method("C", "m", &[("a", "int", false), ("b", "int", false)], None),
        ]);
        let new = snapshot(vec![
            class("C"),
            method("C", "m", &[("a", "int", false)], None),
        ]);
        let findings = run(&rule("PARAMETER_REMOVED"), &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "pkg.C.m");
    }

    #[test]
    fn adding_a_required_parameter_is_added_required_and_an_optional_one_is_not() {
        let old = snapshot(vec![
            class("C"),
            method("C", "m", &[("a", "int", false)], None),
        ]);
        let required = snapshot(vec![
            class("C"),
            method("C", "m", &[("a", "int", false), ("b", "int", false)], None),
        ]);
        let optional = snapshot(vec![
            class("C"),
            method("C", "m", &[("a", "int", false), ("b", "int", true)], None),
        ]);
        assert_eq!(
            run(&rule("PARAMETER_ADDED_REQUIRED"), &old, &required).len(),
            1
        );
        assert!(run(&rule("PARAMETER_ADDED_REQUIRED"), &old, &optional).is_empty());
    }

    #[test]
    fn an_optional_parameter_that_becomes_required_is_changed_required() {
        let old = snapshot(vec![
            class("C"),
            method("C", "m", &[("a", "int", true)], None),
        ]);
        let new = snapshot(vec![
            class("C"),
            method("C", "m", &[("a", "int", false)], None),
        ]);
        let findings = run(&rule("PARAMETER_CHANGED_REQUIRED"), &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public pkg.C.m made the parameter a required"
        );
    }

    #[test]
    fn a_positional_parameter_that_becomes_named_is_changed_kind() {
        let old = snapshot(vec![
            class("C"),
            method("C", "m", &[("a", "int", false)], None),
        ]);
        let mut named = method("C", "m", &[], None);
        named.signature.as_mut().unwrap().params =
            vec![param("a", "int", false, ParamKind::KeywordOnly)];
        let new = snapshot(vec![class("C"), named]);
        let findings = run(&rule("PARAMETER_CHANGED_KIND"), &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public pkg.C.m changed the kind of parameter a: positional -> keyword_only"
        );
    }

    #[test]
    fn swapping_positional_parameters_is_reordered() {
        let old = snapshot(vec![
            class("C"),
            method("C", "m", &[("a", "int", false), ("b", "int", false)], None),
        ]);
        let new = snapshot(vec![
            class("C"),
            method("C", "m", &[("b", "int", false), ("a", "int", false)], None),
        ]);
        let findings = run(&rule("PARAMETER_REORDERED"), &old, &new);
        assert_eq!(findings.len(), 2);
    }

    #[test]
    fn narrowing_a_parameter_is_changed_type_and_widening_is_not() {
        let wide = |t: &str| snapshot(vec![class("C"), method("C", "m", &[("a", t, false)], None)]);
        assert_eq!(
            run(
                &rule("PARAMETER_CHANGED_TYPE"),
                &wide("String?"),
                &wide("String")
            )
            .len(),
            1
        );
        assert!(
            run(
                &rule("PARAMETER_CHANGED_TYPE"),
                &wide("String"),
                &wide("String?")
            )
            .is_empty()
        );
    }

    #[test]
    fn a_parameter_with_dynamic_is_not_graded() {
        let with = |t: &str| snapshot(vec![class("C"), method("C", "m", &[("a", t, false)], None)]);
        assert!(
            run(
                &rule("PARAMETER_CHANGED_TYPE"),
                &with("dynamic"),
                &with("String")
            )
            .is_empty()
        );
    }

    #[test]
    fn widening_a_return_is_changed_return_type_and_narrowing_is_not() {
        let ret = |t: &str| snapshot(vec![class("C"), method("C", "n", &[], Some(t))]);
        assert_eq!(
            run(&rule("RETURN_CHANGED_TYPE"), &ret("int"), &ret("num")).len(),
            1
        );
        assert!(run(&rule("RETURN_CHANGED_TYPE"), &ret("num"), &ret("int")).is_empty());
        assert_eq!(
            run(
                &rule("RETURN_CHANGED_TYPE"),
                &ret("String"),
                &ret("String?")
            )
            .len(),
            1
        );
        assert!(
            run(
                &rule("RETURN_CHANGED_TYPE"),
                &ret("String?"),
                &ret("String")
            )
            .is_empty()
        );
    }

    #[test]
    fn a_record_return_that_changes_shape_is_changed_return_type() {
        let ret = |t: &str| snapshot(vec![class("C"), method("C", "r", &[], Some(t))]);
        let findings = run(
            &rule("RETURN_CHANGED_TYPE"),
            &ret("(int a)"),
            &ret("(int a, int b)"),
        );
        assert_eq!(findings.len(), 1);
    }

    #[test]
    fn a_writable_field_whose_type_changes_is_changed_type_in_both_directions() {
        let field = |t: &str| snapshot(vec![class("C"), member("C", "v", Kind::Field, Some(t))]);
        assert_eq!(
            run(
                &rule("FIELD_CHANGED_TYPE"),
                &field("String"),
                &field("String?")
            )
            .len(),
            1
        );
        assert_eq!(
            run(
                &rule("FIELD_CHANGED_TYPE"),
                &field("String?"),
                &field("String")
            )
            .len(),
            1
        );
    }

    #[test]
    fn a_getter_only_type_change_that_narrows_is_not_changed_type() {
        let prop = |t: &str| {
            snapshot(vec![
                class("C"),
                with_modifiers(member("C", "v", Kind::Property, Some(t)), &["get"]),
            ])
        };
        assert!(
            run(
                &rule("FIELD_CHANGED_TYPE"),
                &prop("String?"),
                &prop("String")
            )
            .is_empty()
        );
        assert_eq!(
            run(
                &rule("FIELD_CHANGED_TYPE"),
                &prop("String"),
                &prop("String?")
            )
            .len(),
            1
        );
    }

    #[test]
    fn a_field_that_gains_final_is_became_final() {
        let old = snapshot(vec![class("C"), member("C", "v", Kind::Field, Some("int"))]);
        let new = snapshot(vec![
            class("C"),
            with_modifiers(member("C", "v", Kind::Field, Some("int")), &["final"]),
        ]);
        assert_eq!(run(&rule("FIELD_BECAME_FINAL"), &old, &new).len(), 1);
    }

    #[test]
    fn an_instance_member_that_becomes_static_is_became_static() {
        let old = snapshot(vec![class("C"), method("C", "m", &[], None)]);
        let new = snapshot(vec![
            class("C"),
            with_modifiers(method("C", "m", &[], None), &["static"]),
        ]);
        assert_eq!(run(&rule("MEMBER_BECAME_STATIC"), &old, &new).len(), 1);
        assert_eq!(run(&rule("MEMBER_BECAME_INSTANCE"), &new, &old).len(), 1);
    }

    #[test]
    fn a_class_that_becomes_abstract_is_became_abstract() {
        let old = snapshot(vec![class("C")]);
        let new = snapshot(vec![with_modifiers(class("C"), &["abstract"])]);
        assert_eq!(run(&rule("CLASS_BECAME_ABSTRACT"), &old, &new).len(), 1);
    }

    #[test]
    fn a_writable_field_that_becomes_a_read_only_property_is_breaking() {
        let old = snapshot(vec![
            class("C"),
            member("C", "v", Kind::Field, Some("String")),
        ]);
        let new = snapshot(vec![
            class("C"),
            with_modifiers(member("C", "v", Kind::Property, Some("String")), &["get"]),
        ]);
        let findings = run(&rule("FIELD_BECAME_PROPERTY"), &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "pkg.C.v");
    }

    #[test]
    fn a_writable_field_that_gains_a_getter_and_setter_is_not_a_read_only_property() {
        let old = snapshot(vec![
            class("C"),
            member("C", "v", Kind::Field, Some("bool")),
        ]);
        let new = snapshot(vec![
            class("C"),
            with_modifiers(member("C", "v", Kind::Property, Some("bool")), &["get"]),
            with_modifiers(member("C", "v=", Kind::Property, Some("bool")), &["set"]),
        ]);
        assert!(run(&rule("FIELD_BECAME_PROPERTY"), &old, &new).is_empty());
    }

    #[test]
    fn a_member_added_to_an_abstract_class_is_added_to_implementable() {
        let abstract_c = with_modifiers(class("C"), &["abstract"]);
        let old = snapshot(vec![abstract_c.clone()]);
        let new = snapshot(vec![abstract_c, method("C", "extra", &[], None)]);
        assert_eq!(
            run(&rule("MEMBER_ADDED_TO_IMPLEMENTABLE"), &old, &new).len(),
            1
        );
    }

    #[test]
    fn a_member_added_to_a_final_class_is_not_added_to_implementable() {
        let final_c = with_modifiers(class("C"), &["final"]);
        let old = snapshot(vec![final_c.clone()]);
        let new = snapshot(vec![final_c, method("C", "extra", &[], None)]);
        assert!(run(&rule("MEMBER_ADDED_TO_IMPLEMENTABLE"), &old, &new).is_empty());
    }

    #[test]
    fn a_record_parameter_that_changes_is_changed_type() {
        let with = |t: &str| snapshot(vec![class("C"), method("C", "m", &[("a", t, false)], None)]);
        assert_eq!(
            run(
                &rule("PARAMETER_CHANGED_TYPE"),
                &with("(int a)"),
                &with("(int a, int b)")
            )
            .len(),
            1
        );
    }

    #[test]
    fn a_type_the_snapshot_cannot_decide_is_not_reported() {
        let ret = |t: &str| snapshot(vec![class("C"), method("C", "n", &[], Some(t))]);
        assert!(run(&rule("RETURN_CHANGED_TYPE"), &ret("T"), &ret("U")).is_empty());
    }

    #[test]
    fn a_generic_type_is_named_by_its_simple_name() {
        assert_eq!(tname("List<num>?"), "List");
        assert_eq!(tname("Map<String, int>"), "Map");
        assert!(tnull("int?") && !tnull("int"));
    }

    #[test]
    fn a_class_that_becomes_final_is_became_final() {
        let old = snapshot(vec![class("C")]);
        let new = snapshot(vec![with_modifiers(class("C"), &["final"])]);
        assert_eq!(run(&rule("CLASS_BECAME_FINAL"), &old, &new).len(), 1);
        assert!(run(&rule("CLASS_BECAME_FINAL"), &new, &old).is_empty());
    }

    #[test]
    fn a_class_that_becomes_an_enum_is_changed_kind() {
        let old = snapshot(vec![class("C")]);
        let new = snapshot(vec![public(Symbol::new("pkg.C", Kind::Enum, "C"))]);
        let findings = run(&rule("OBJECT_CHANGED_KIND"), &old, &new);
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.contains("Enum"));
    }

    #[test]
    fn a_public_symbol_that_becomes_private_is_narrowed() {
        let old = snapshot(vec![class("C")]);
        let mut hidden = class("C");
        hidden.visibility = ModelVisibility::Private;
        let new = snapshot(vec![hidden]);
        assert_eq!(run(&rule("VISIBILITY_NARROWED"), &old, &new).len(), 1);
    }

    #[test]
    fn a_constant_whose_value_changes_is_constant_value_changed() {
        let konst = |v: &str| {
            let mut s = public(Symbol::new("pkg.K", Kind::Constant, "K"));
            s.value = Some(v.into());
            snapshot(vec![s])
        };
        assert_eq!(
            run(&rule("CONSTANT_VALUE_CHANGED"), &konst("1"), &konst("2")).len(),
            1
        );
        assert!(run(&rule("CONSTANT_VALUE_CHANGED"), &konst("1"), &konst("1")).is_empty());
    }

    #[test]
    fn a_parameter_default_that_changes_is_changed_default() {
        let with_default = |d: &str| {
            let mut m = method("C", "m", &[("a", "int", true)], None);
            m.signature.as_mut().unwrap().params[0].default = Some(d.into());
            snapshot(vec![class("C"), m])
        };
        assert_eq!(
            run(
                &rule("PARAMETER_CHANGED_DEFAULT"),
                &with_default("1"),
                &with_default("2")
            )
            .len(),
            1
        );
        assert!(
            run(
                &rule("PARAMETER_CHANGED_DEFAULT"),
                &with_default("1"),
                &with_default("1")
            )
            .is_empty()
        );
    }
}
