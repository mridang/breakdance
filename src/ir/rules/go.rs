//! The Go breakage rules. Each one is an apidiff message (golang.org/x/exp/apidiff) read from the
//! IR tables. Symbols are matched by qualified name across the two snapshots. A symbol is public
//! when it and every enclosing symbol are public, so a method of an unexported type is not API.

use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use crate::ir::schema::{IrModifier, IrParam, IrSignature, IrSymbol, IrType};
use crate::store::db;
use anyhow::Result;
use rusqlite::{Connection, Row};
use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};
use std::collections::{BTreeSet, HashMap, HashSet};

/// The Go rules, in the order apidiff reports them.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(Breakage {
            id: "OBJECT_REMOVED",
            message: "public {kind} {symbol} was removed",
            compare: object_removed,
        }),
        Box::new(Breakage {
            id: "OBJECT_CHANGED_KIND",
            message: "public {symbol} changed kind: {detail}",
            compare: object_changed_kind,
        }),
        Box::new(Breakage {
            id: "TYPE_CHANGED",
            message: "public {symbol} changed type: {detail}",
            compare: type_changed,
        }),
        Box::new(Breakage {
            id: "CONSTANT_VALUE_CHANGED",
            message: "public {symbol} changed value: {detail}",
            compare: constant_value_changed,
        }),
        Box::new(Breakage {
            id: "PARAMETER_CHANGED_TYPE",
            message: "public {symbol} changed parameter {detail}",
            compare: parameter_changed_type,
        }),
        Box::new(Breakage {
            id: "PARAMETER_REMOVED",
            message: "public {symbol} removed parameter {detail}",
            compare: parameter_removed,
        }),
        Box::new(Breakage {
            id: "PARAMETER_ADDED_REQUIRED",
            message: "public {symbol} added required parameter {detail}",
            compare: parameter_added_required,
        }),
        Box::new(Breakage {
            id: "RETURN_CHANGED_TYPE",
            message: "public {symbol} changed result type: {detail}",
            compare: return_changed_type,
        }),
        Box::new(Breakage {
            id: "INTERFACE_NO_LONGER_IMPLEMENTS",
            message: "public {symbol} no longer implements {detail}",
            compare: interface_no_longer_implements,
        }),
        Box::new(Breakage {
            id: "INTERFACE_METHOD_ADDED",
            message: "public {symbol} gained method {detail}",
            compare: interface_method_added,
        }),
    ]
}

/// One breakage. `compare` reads both sides and returns the places where the public API broke.
struct Breakage {
    id: &'static str,
    message: &'static str,
    compare: fn(&Side, &Side) -> Vec<Hit>,
}

/// One place a rule found. `detail` is the rule's own words for the change (a type pair, a value
/// pair, an interface name); `kind` is the symbol's kind word, used by the removal message.
struct Hit {
    symbol: String,
    kind: String,
    detail: String,
    file: Option<String>,
    line: Option<i64>,
}

impl Rule for Breakage {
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
        let old = Side::load(conn, pair.old)?;
        let new = Side::load(conn, pair.new)?;
        Ok((self.compare)(&old, &new)
            .into_iter()
            .map(|hit| Finding {
                rule: self.id,
                severity: Severity::Breaking,
                message: render(
                    self.message,
                    &[
                        ("kind", &hit.kind),
                        ("symbol", &hit.symbol),
                        ("detail", &hit.detail),
                    ],
                ),
                symbol: hit.symbol,
                file: hit.file,
                line: hit.line,
            })
            .collect())
    }
}

/// One symbol of a snapshot, with the facts the Go rules compare.
struct Symbol {
    qualified: String,
    kind: Option<String>,
    source_kind: String,
    value: Option<String>,
    type_text: Option<String>,
    /// True when the symbol has a signature row (a callable).
    callable: bool,
    /// True when the type is written as an alias (`type U = T`), not a defined type (`type U T`).
    alias: bool,
    /// The written result type of a callable; `None` when it has none.
    returns: Option<String>,
    params: Vec<Param>,
    file: Option<String>,
    line: Option<i64>,
}

struct Param {
    position: i64,
    name: String,
    type_text: Option<String>,
}

/// One snapshot as the Go rules see it.
struct Side {
    symbols: Vec<Symbol>,
    index: HashMap<String, usize>,
    /// Qualified names of the public symbols (public, with every enclosing symbol public too).
    public: HashSet<String>,
    /// Method names by the qualified name of their container.
    methods: HashMap<String, BTreeSet<String>>,
}

impl Side {
    fn load(conn: &Connection, snapshot: i64) -> Result<Side> {
        let rows = symbol_rows(conn, snapshot)?;
        let returns = signature_rows(conn, snapshot)?;
        let mut params = param_rows(conn, snapshot)?;
        let aliases = alias_ids(conn, snapshot)?;
        let public_ids = public_ids(&rows);

        let mut side = Side {
            symbols: Vec::with_capacity(rows.len()),
            index: HashMap::with_capacity(rows.len()),
            public: HashSet::new(),
            methods: HashMap::new(),
        };
        for row in rows {
            if row.source_kind == "method" {
                if let Some(container) = &row.parent_name {
                    side.methods
                        .entry(container.clone())
                        .or_default()
                        .insert(row.name.clone());
                }
            }
            if public_ids.contains(&row.id) {
                side.public.insert(row.qualified.clone());
            }
            let signature = returns.get(&row.id);
            side.index.insert(row.qualified.clone(), side.symbols.len());
            side.symbols.push(Symbol {
                callable: signature.is_some(),
                alias: aliases.contains(&row.id),
                returns: signature.cloned().flatten(),
                params: params.remove(&row.id).unwrap_or_default(),
                qualified: row.qualified,
                kind: row.kind,
                source_kind: row.source_kind,
                value: row.value.filter(|v| !v.is_empty()),
                type_text: row.type_text,
                file: row.file,
                line: row.line,
            });
        }
        Ok(side)
    }

    fn get(&self, qualified: &str) -> Option<&Symbol> {
        self.index.get(qualified).map(|&i| &self.symbols[i])
    }

    /// Whether `i` is in the method set of `t` under the rule of gimpl: every method name the
    /// interface requires is a method of the type.
    fn implements(&self, t: &str, i: &str) -> bool {
        match self.methods.get(i) {
            None => true,
            Some(required) => {
                let have = self.methods.get(t);
                required
                    .iter()
                    .all(|name| have.is_some_and(|h| h.contains(name)))
            }
        }
    }
}

/// Both sides of every symbol that is public on both sides, in the old snapshot's order.
fn public_pairs<'a>(old: &'a Side, new: &'a Side) -> Vec<(&'a Symbol, &'a Symbol)> {
    old.symbols
        .iter()
        .filter(|s| old.public.contains(&s.qualified) && new.public.contains(&s.qualified))
        .filter_map(|o| new.get(&o.qualified).map(|n| (o, n)))
        .collect()
}

/// The location a finding points at: the new side when it has the symbol, else the old one.
fn hit(symbol: &Symbol, located: &Symbol, detail: String) -> Hit {
    Hit {
        symbol: symbol.qualified.clone(),
        kind: symbol
            .kind
            .clone()
            .unwrap_or_else(|| symbol.source_kind.clone()),
        detail,
        file: located.file.clone(),
        line: located.line,
    }
}

fn written(text: &Option<String>) -> &str {
    text.as_deref().unwrap_or("")
}

/// apidiff "X: removed": a public old symbol has no symbol with its qualified name in the new one.
fn object_removed(old: &Side, new: &Side) -> Vec<Hit> {
    old.symbols
        .iter()
        .filter(|s| old.public.contains(&s.qualified) && !new.index.contains_key(&s.qualified))
        .map(|s| hit(s, s, String::new()))
        .collect()
}

/// apidiff "X: changed from var to const": the same public symbol has a different kind.
fn object_changed_kind(old: &Side, new: &Side) -> Vec<Hit> {
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| o.source_kind != n.source_kind)
        .map(|(o, n)| {
            let detail = format!("{} -> {}", o.source_kind, n.source_kind);
            hit(n, n, detail)
        })
        .collect()
}

/// apidiff "X: changed from A to B" for variables, aliases, constants and fields. Only symbols
/// without a signature carry a type to compare. An alias that becomes a defined type changes type
/// even when both name the same type (`type U = T` to `type U T`), so it is flagged as well.
fn type_changed(old: &Side, new: &Side) -> Vec<Hit> {
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| {
            o.source_kind == n.source_kind
                && !o.callable
                && !n.callable
                && (o.type_text != n.type_text || alias_became_defined(o, n))
        })
        .map(|(o, n)| {
            let detail = if alias_became_defined(o, n) {
                format!(
                    "alias of {} -> defined type {}",
                    written(&o.type_text),
                    written(&n.type_text)
                )
            } else {
                format!("{} -> {}", written(&o.type_text), written(&n.type_text))
            };
            hit(n, n, detail)
        })
        .collect()
}

fn alias_became_defined(old: &Symbol, new: &Symbol) -> bool {
    old.alias && !new.alias
}

/// apidiff "X: value changed from 1 to -1": a public constant's value differs (both recorded).
fn constant_value_changed(old: &Side, new: &Side) -> Vec<Hit> {
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| {
            o.source_kind == "constant"
                && n.source_kind == "constant"
                && matches!((&o.value, &n.value), (Some(ov), Some(nv)) if ov != nv)
        })
        .map(|(o, n)| {
            let detail = format!(
                "{} -> {}",
                o.value.as_deref().unwrap_or(""),
                n.value.as_deref().unwrap_or("")
            );
            hit(n, n, detail)
        })
        .collect()
}

/// apidiff "changed parameter x of F": the parameter at the same position of a public function or
/// method has a different written type. Names are not compared; apidiff matches by position.
fn parameter_changed_type(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in public_pairs(old, new) {
        if !matches!(o.source_kind.as_str(), "function" | "method") {
            continue;
        }
        for param in &o.params {
            let Some(counterpart) = n.params.iter().find(|p| p.position == param.position) else {
                continue;
            };
            if param.type_text != counterpart.type_text {
                let detail = format!(
                    "{}: {} -> {}",
                    param.name,
                    written(&param.type_text),
                    written(&counterpart.type_text)
                );
                hits.push(hit(n, n, detail));
            }
        }
    }
    hits
}

/// apidiff "changed result type": a public callable's written result type changed, or the result
/// disappeared. A result that appears where there was none is not a break.
fn return_changed_type(old: &Side, new: &Side) -> Vec<Hit> {
    public_pairs(old, new)
        .into_iter()
        .filter_map(|(o, n)| {
            let before = o.returns.as_ref()?;
            let detail = match n.returns.as_deref() {
                Some(after) if after != before => format!("{before} -> {after}"),
                None => format!("{before} -> (none)"),
                Some(_) => return None,
            };
            Some(hit(n, n, detail))
        })
        .collect()
}

/// apidiff "T: no longer implements I": a public type implemented a public interface in the old
/// snapshot and does not in the new one.
fn interface_no_longer_implements(old: &Side, new: &Side) -> Vec<Hit> {
    let pairs = public_pairs(old, new);
    let interfaces: Vec<&Symbol> = pairs
        .iter()
        .filter(|(s, _)| s.source_kind == "interface")
        .map(|(s, _)| *s)
        .collect();
    let mut hits = Vec::new();
    for (t, _) in pairs
        .iter()
        .filter(|(s, _)| matches!(s.source_kind.as_str(), "type_alias" | "struct"))
    {
        for i in &interfaces {
            if old.implements(&t.qualified, &i.qualified)
                && !new.implements(&t.qualified, &i.qualified)
            {
                hits.push(hit(t, t, i.qualified.clone()));
            }
        }
    }
    hits
}

fn is_callable(symbol: &Symbol) -> bool {
    matches!(symbol.source_kind.as_str(), "function" | "method")
}

/// The parameters written as `name: type`, joined with commas, for a message.
fn written_params(params: &[Param]) -> String {
    params
        .iter()
        .map(|p| format!("{}: {}", p.name, written(&p.type_text)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// apidiff "changed parameter" for a function that lost its trailing parameters. Every call that
/// passed them no longer compiles.
fn parameter_removed(old: &Side, new: &Side) -> Vec<Hit> {
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| is_callable(n) && n.params.len() < o.params.len())
        .map(|(o, n)| hit(n, n, written_params(&o.params[n.params.len()..])))
        .collect()
}

/// apidiff "changed parameter" for a function that gained trailing parameters. Go has no optional
/// parameters, so every call that omits the new one breaks.
fn parameter_added_required(old: &Side, new: &Side) -> Vec<Hit> {
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| is_callable(n) && n.params.len() > o.params.len())
        .map(|(o, n)| hit(n, n, written_params(&n.params[o.params.len()..])))
        .collect()
}

/// apidiff "I: added method M": a public interface gained an exported method, so each type that
/// implemented it no longer does. Reported against the interface.
fn interface_method_added(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in public_pairs(old, new) {
        if o.source_kind != "interface" || n.source_kind != "interface" {
            continue;
        }
        let before = old.methods.get(&o.qualified);
        let Some(after) = new.methods.get(&n.qualified) else {
            continue;
        };
        for name in after {
            let exported = name.starts_with(char::is_uppercase);
            if exported && !before.is_some_and(|b| b.contains(name)) {
                hits.push(hit(n, n, name.clone()));
            }
        }
    }
    hits
}

/// The public set: a symbol is public when its own visibility and every enclosing symbol's
/// visibility is public. A parent that is not in the snapshot makes its children non-public.
fn public_ids(rows: &[SymbolRow]) -> HashSet<i64> {
    let by_id: HashMap<i64, &SymbolRow> = rows.iter().map(|r| (r.id, r)).collect();
    let mut memo = HashMap::new();
    rows.iter()
        .filter(|r| is_public(r.id, &by_id, &mut memo))
        .map(|r| r.id)
        .collect()
}

fn is_public(id: i64, by_id: &HashMap<i64, &SymbolRow>, memo: &mut HashMap<i64, bool>) -> bool {
    if let Some(&known) = memo.get(&id) {
        return known;
    }
    let Some(row) = by_id.get(&id) else {
        return false;
    };
    let own = row.visibility.as_deref() == Some("public");
    let enclosing = match (&row.parent_name, row.parent_id) {
        (None, _) => true,
        (Some(name), _) if name.is_empty() => true,
        (Some(_), Some(parent)) => is_public(parent, by_id, memo),
        (Some(_), None) => false,
    };
    let result = own && enclosing;
    memo.insert(id, result);
    result
}

/// One row of `ir_symbol` with its written type text.
struct SymbolRow {
    id: i64,
    qualified: String,
    name: String,
    kind: Option<String>,
    source_kind: String,
    visibility: Option<String>,
    parent_id: Option<i64>,
    parent_name: Option<String>,
    value: Option<String>,
    type_text: Option<String>,
    file: Option<String>,
    line: Option<i64>,
}

impl SymbolRow {
    fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(SymbolRow {
            id: row.get("id")?,
            qualified: row.get("qualified_name")?,
            name: row.get("name")?,
            kind: row.get("kind")?,
            source_kind: row.get("source_kind")?,
            visibility: row.get("visibility")?,
            parent_id: row.get("parent_id")?,
            parent_name: row.get("parent_name")?,
            value: row.get("value")?,
            type_text: row.get("type_text")?,
            file: row.get("file")?,
            line: row.get("line")?,
        })
    }
}

/// The ids of the symbols written as aliases. Both adapters record an alias with the modifier
/// `alias` and a defined type with `defined`.
fn alias_ids(conn: &Connection, snapshot: i64) -> Result<HashSet<i64>> {
    let ids = db::fetch(conn, &alias_query(snapshot), |row| {
        row.get::<_, i64>("symbol_id")
    })?;
    Ok(ids.into_iter().collect())
}

fn alias_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrModifier::Table, IrModifier::SymbolId))
        .from(IrModifier::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id))
                .equals((IrModifier::Table, IrModifier::SymbolId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
        .and_where(Expr::col((IrModifier::Table, IrModifier::SourceKeyword)).eq("alias"));
    q
}

fn symbol_rows(conn: &Connection, snapshot: i64) -> Result<Vec<SymbolRow>> {
    Ok(db::fetch(
        conn,
        &symbol_query(snapshot),
        SymbolRow::from_row,
    )?)
}

fn symbol_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrSymbol::Table, IrSymbol::Id))
        .column((IrSymbol::Table, IrSymbol::Name))
        .column((IrSymbol::Table, IrSymbol::QualifiedName))
        .column((IrSymbol::Table, IrSymbol::Kind))
        .column((IrSymbol::Table, IrSymbol::SourceKind))
        .column((IrSymbol::Table, IrSymbol::Visibility))
        .column((IrSymbol::Table, IrSymbol::ParentId))
        .column((IrSymbol::Table, IrSymbol::ParentName))
        .column((IrSymbol::Table, IrSymbol::Value))
        .column((IrSymbol::Table, IrSymbol::File))
        .column((IrSymbol::Table, IrSymbol::Line))
        .expr_as(
            Expr::col((IrType::Table, IrType::Text)),
            Alias::new("type_text"),
        )
        .from(IrSymbol::Table)
        .left_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id)).equals((IrSymbol::Table, IrSymbol::TypeId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
        .order_by((IrSymbol::Table, IrSymbol::Id), Order::Asc);
    q
}

/// Written result type per callable that has a signature. `None` is a signature with no result.
fn signature_rows(conn: &Connection, snapshot: i64) -> Result<HashMap<i64, Option<String>>> {
    let rows = db::fetch(conn, &signature_query(snapshot), |row| {
        Ok((
            row.get::<_, i64>("symbol_id")?,
            row.get::<_, Option<String>>("returns")?,
        ))
    })?;
    Ok(rows.into_iter().collect())
}

fn signature_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrSignature::Table, IrSignature::SymbolId))
        .expr_as(
            Expr::col((IrType::Table, IrType::Text)),
            Alias::new("returns"),
        )
        .from(IrSignature::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id))
                .equals((IrSignature::Table, IrSignature::SymbolId)),
        )
        .left_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id))
                .equals((IrSignature::Table, IrSignature::ReturnsTypeId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot));
    q
}

/// Parameters per callable, in position order. The receiver is not a parameter.
fn param_rows(conn: &Connection, snapshot: i64) -> Result<HashMap<i64, Vec<Param>>> {
    let rows = db::fetch(conn, &param_query(snapshot), |row| {
        Ok((
            row.get::<_, i64>("symbol_id")?,
            Param {
                position: row.get("position")?,
                name: row.get("name")?,
                type_text: row.get("type_text")?,
            },
        ))
    })?;
    let mut by_symbol: HashMap<i64, Vec<Param>> = HashMap::new();
    for (symbol, param) in rows {
        by_symbol.entry(symbol).or_default().push(param);
    }
    Ok(by_symbol)
}

fn param_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrParam::Table, IrParam::SymbolId))
        .column((IrParam::Table, IrParam::Position))
        .column((IrParam::Table, IrParam::Name))
        .expr_as(
            Expr::col((IrType::Table, IrType::Text)),
            Alias::new("type_text"),
        )
        .from(IrParam::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id)).equals((IrParam::Table, IrParam::SymbolId)),
        )
        .left_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id)).equals((IrParam::Table, IrParam::TypeId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
        .order_by((IrParam::Table, IrParam::SymbolId), Order::Asc)
        .order_by((IrParam::Table, IrParam::Position), Order::Asc);
    q
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::load::load;
    use crate::model::{
        Kind, Location, Origin, Param as ModelParam, ParamKind, SCHEMA_VERSION, Signature,
        Snapshot, SourceInfo, Symbol as ModelSymbol, TypeRef, Visibility,
    };
    use std::collections::BTreeMap;

    fn ty(text: &str) -> TypeRef {
        TypeRef {
            text: text.into(),
            origin: Origin::Unknown,
            target: None,
            args: vec![],
            nullable: None,
        }
    }

    fn symbol(id: &str, kind: Kind, parent: Option<&str>) -> ModelSymbol {
        ModelSymbol {
            id: id.into(),
            kind,
            name: id.rsplit('.').next().unwrap().into(),
            parent: parent.map(Into::into),
            visibility: Visibility::Public,
            modifiers: vec![],
            type_params: vec![],
            supertypes: vec![],
            signature: None,
            ty: None,
            value: None,
            deprecated: None,
            internal: false,
            docs: None,
            annotations: vec![],
            location: Some(Location {
                file: "lib.go".into(),
                line: 7,
            }),
            ext: BTreeMap::new(),
        }
    }

    fn variable(id: &str, text: &str) -> ModelSymbol {
        let mut s = symbol(id, Kind::Variable, Some("example.com/lib"));
        s.ty = Some(ty(text));
        s
    }

    fn type_alias(id: &str, modifier: &str, text: &str) -> ModelSymbol {
        let mut s = symbol(id, Kind::TypeAlias, Some("example.com/lib"));
        s.modifiers = vec![modifier.into()];
        s.ty = Some(ty(text));
        s
    }

    fn function(id: &str, params: &[(&str, &str)], returns: Option<&str>) -> ModelSymbol {
        let mut s = symbol(id, Kind::Function, Some("example.com/lib"));
        s.signature = Some(Signature {
            params: params
                .iter()
                .map(|(name, text)| ModelParam {
                    name: (*name).into(),
                    kind: ParamKind::Positional,
                    ty: Some(ty(text)),
                    optional: false,
                    default: None,
                })
                .collect(),
            returns: returns.map(ty),
            throws: vec![],
        });
        s
    }

    fn package() -> ModelSymbol {
        let mut s = symbol("example.com/lib", Kind::Package, None);
        s.parent = None;
        s
    }

    fn snapshot(symbols: Vec<ModelSymbol>) -> Snapshot {
        let mut all = vec![package()];
        all.extend(symbols);
        Snapshot {
            schema_version: SCHEMA_VERSION,
            language: "go".into(),
            package: "example.com/lib".into(),
            source: SourceInfo {
                tool: "test".into(),
                tool_version: None,
                format_version: None,
            },
            symbols: all,
            unresolved: vec![],
        }
    }

    /// Loads both snapshots into one database and runs the rule with the given id.
    fn run(id: &str, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
        let mut conn = Connection::open_in_memory().unwrap();
        let old_id = load(&mut conn, old).unwrap();
        let new_id = load(&mut conn, new).unwrap();
        let rule = rules()
            .into_iter()
            .find(|r| r.id() == id)
            .unwrap_or_else(|| panic!("no rule {id}"));
        rule.check(
            &conn,
            SnapshotPair {
                old: old_id,
                new: new_id,
            },
        )
        .unwrap()
    }

    /// The plan of each query for one snapshot: no full scan of `ir_symbol`, which every rule
    /// filters by snapshot.
    #[test]
    fn the_queries_read_one_snapshot_through_indexes() {
        use sea_query::{ExplainStatement, SqliteQueryBuilder};
        let conn = Connection::open_in_memory().unwrap();
        crate::ir::schema::create(&conn).unwrap();
        for (name, query) in [
            ("symbol", symbol_query(1)),
            ("signature", signature_query(1)),
            ("param", param_query(1)),
        ] {
            let plan = ExplainStatement::new()
                .statement(query)
                .query_plan()
                .to_string(SqliteQueryBuilder);
            let mut stmt = conn.prepare(&plan).unwrap();
            let details: Vec<String> = stmt
                .query_map([], |row| row.get::<_, String>(3))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap();
            let joined = details.join(" | ");
            assert!(!joined.contains("SCAN ir_symbol"), "{name}: {joined}");
        }
    }

    #[test]
    fn the_rules_are_the_apidiff_breakages_in_order() {
        let ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
        assert_eq!(
            ids,
            [
                "OBJECT_REMOVED",
                "OBJECT_CHANGED_KIND",
                "TYPE_CHANGED",
                "CONSTANT_VALUE_CHANGED",
                "PARAMETER_CHANGED_TYPE",
                "PARAMETER_REMOVED",
                "PARAMETER_ADDED_REQUIRED",
                "RETURN_CHANGED_TYPE",
                "INTERFACE_NO_LONGER_IMPLEMENTS",
                "INTERFACE_METHOD_ADDED",
            ]
        );
    }

    #[test]
    fn a_parameter_dropped_from_a_public_function_is_flagged() {
        let old = snapshot(vec![function(
            "example.com/lib.F",
            &[("a", "int"), ("b", "string")],
            None,
        )]);
        let new = snapshot(vec![function("example.com/lib.F", &[("a", "int")], None)]);
        let findings = run("PARAMETER_REMOVED", &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public example.com/lib.F removed parameter b: string"
        );
    }

    #[test]
    fn a_parameter_added_to_a_public_function_is_flagged_as_required() {
        let old = snapshot(vec![function("example.com/lib.F", &[("a", "int")], None)]);
        let new = snapshot(vec![function(
            "example.com/lib.F",
            &[("a", "int"), ("b", "string")],
            None,
        )]);
        let findings = run("PARAMETER_ADDED_REQUIRED", &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public example.com/lib.F added required parameter b: string"
        );
        assert!(run("PARAMETER_REMOVED", &old, &new).is_empty());
    }

    #[test]
    fn an_exported_method_added_to_a_public_interface_is_flagged() {
        let interface = |methods: &[&str]| {
            let mut out = vec![symbol(
                "example.com/lib.I",
                Kind::Interface,
                Some("example.com/lib"),
            )];
            for m in methods {
                out.push(symbol(
                    &format!("example.com/lib.I.{m}"),
                    Kind::Method,
                    Some("example.com/lib.I"),
                ));
            }
            out
        };
        let old = snapshot(interface(&["M"]));
        let new = snapshot(interface(&["M", "N"]));
        let findings = run("INTERFACE_METHOD_ADDED", &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "example.com/lib.I");
        assert_eq!(
            findings[0].message,
            "public example.com/lib.I gained method N"
        );
    }

    #[test]
    fn removing_a_public_function_gives_one_object_removed_finding() {
        let old = snapshot(vec![function("example.com/lib.New", &[], None)]);
        let new = snapshot(vec![]);
        let findings = run("OBJECT_REMOVED", &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "example.com/lib.New");
        assert_eq!(
            findings[0].message,
            "public Function example.com/lib.New was removed"
        );
        assert_eq!(findings[0].file.as_deref(), Some("lib.go"));
    }

    #[test]
    fn a_method_of_an_unexported_type_is_not_api() {
        let hidden = |id: &str| {
            let mut s = symbol(id, Kind::Struct, Some("example.com/lib"));
            s.visibility = Visibility::Private;
            s
        };
        let mut method = symbol(
            "example.com/lib.hidden.Do",
            Kind::Method,
            Some("example.com/lib.hidden"),
        );
        method.signature = Some(Signature {
            params: vec![],
            returns: None,
            throws: vec![],
        });
        let old = snapshot(vec![hidden("example.com/lib.hidden"), method]);
        let new = snapshot(vec![]);
        assert!(run("OBJECT_REMOVED", &old, &new).is_empty());
    }

    #[test]
    fn a_variable_that_becomes_a_constant_is_flagged() {
        let old = snapshot(vec![variable("example.com/lib.V", "int")]);
        let mut konst = symbol("example.com/lib.V", Kind::Constant, Some("example.com/lib"));
        konst.ty = Some(ty("int"));
        let new = snapshot(vec![konst]);
        let findings = run("OBJECT_CHANGED_KIND", &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public example.com/lib.V changed kind: variable -> constant"
        );
    }

    #[test]
    fn a_variable_whose_type_changes_is_flagged() {
        let old = snapshot(vec![variable("example.com/lib.V", "int")]);
        let new = snapshot(vec![variable("example.com/lib.V", "string")]);
        let findings = run("TYPE_CHANGED", &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public example.com/lib.V changed type: int -> string"
        );
    }

    #[test]
    fn a_function_whose_signature_is_the_same_text_is_not_a_type_change() {
        let old = snapshot(vec![function("example.com/lib.F", &[("a", "int")], None)]);
        let new = snapshot(vec![function("example.com/lib.F", &[("a", "int")], None)]);
        assert!(run("TYPE_CHANGED", &old, &new).is_empty());
    }

    #[test]
    fn an_alias_that_becomes_a_defined_type_is_flagged_even_with_the_same_type() {
        let old = snapshot(vec![type_alias("example.com/lib.U", "alias", "int")]);
        let new = snapshot(vec![type_alias("example.com/lib.U", "defined", "int")]);
        let findings = run("TYPE_CHANGED", &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public example.com/lib.U changed type: alias of int -> defined type int"
        );
    }

    #[test]
    fn an_alias_that_stays_an_alias_is_not_a_type_change() {
        let old = snapshot(vec![type_alias("example.com/lib.U", "alias", "int")]);
        let new = snapshot(vec![type_alias("example.com/lib.U", "alias", "int")]);
        assert!(run("TYPE_CHANGED", &old, &new).is_empty());
    }

    #[test]
    fn a_constant_whose_value_changes_is_flagged() {
        let constant = |value: &str| {
            let mut s = symbol("example.com/lib.C", Kind::Constant, Some("example.com/lib"));
            s.value = Some(value.into());
            s
        };
        let old = snapshot(vec![constant("1")]);
        let new = snapshot(vec![constant("-1")]);
        let findings = run("CONSTANT_VALUE_CHANGED", &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public example.com/lib.C changed value: 1 -> -1"
        );
    }

    #[test]
    fn a_parameter_whose_type_changes_is_flagged_by_position() {
        let old = snapshot(vec![function("example.com/lib.F", &[("a", "int")], None)]);
        let new = snapshot(vec![function(
            "example.com/lib.F",
            &[("b", "string")],
            None,
        )]);
        let findings = run("PARAMETER_CHANGED_TYPE", &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "public example.com/lib.F changed parameter a: int -> string"
        );
    }

    #[test]
    fn a_changed_or_removed_result_type_is_flagged() {
        let old = snapshot(vec![function("example.com/lib.F", &[], Some("int"))]);
        let changed = snapshot(vec![function("example.com/lib.F", &[], Some("string"))]);
        let removed = snapshot(vec![function("example.com/lib.F", &[], None)]);
        assert_eq!(
            run("RETURN_CHANGED_TYPE", &old, &changed)[0].message,
            "public example.com/lib.F changed result type: int -> string"
        );
        assert_eq!(
            run("RETURN_CHANGED_TYPE", &old, &removed)[0].message,
            "public example.com/lib.F changed result type: int -> (none)"
        );
        assert!(run("RETURN_CHANGED_TYPE", &removed, &old).is_empty());
    }

    #[test]
    fn a_type_that_drops_an_interface_method_is_flagged() {
        let interface = |methods: &[&str]| {
            let mut out = vec![symbol(
                "example.com/lib.I",
                Kind::Interface,
                Some("example.com/lib"),
            )];
            for m in methods {
                out.push(symbol(
                    &format!("example.com/lib.I.{m}"),
                    Kind::Method,
                    Some("example.com/lib.I"),
                ));
            }
            out
        };
        let concrete = |methods: &[&str]| {
            let mut out = vec![symbol(
                "example.com/lib.T",
                Kind::Struct,
                Some("example.com/lib"),
            )];
            for m in methods {
                out.push(symbol(
                    &format!("example.com/lib.T.{m}"),
                    Kind::Method,
                    Some("example.com/lib.T"),
                ));
            }
            out
        };
        let mut old_symbols = interface(&["M"]);
        old_symbols.extend(concrete(&["M"]));
        let mut new_symbols = interface(&["M"]);
        new_symbols.extend(concrete(&[]));
        let findings = run(
            "INTERFACE_NO_LONGER_IMPLEMENTS",
            &snapshot(old_symbols),
            &snapshot(new_symbols),
        );
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "example.com/lib.T");
        assert_eq!(
            findings[0].message,
            "public example.com/lib.T no longer implements example.com/lib.I"
        );
    }
}
