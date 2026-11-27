//! Persistent SQLite store. Each import is one revision: the verbatim input bytes (a blob with
//! its SHA-256) plus every fact of the normalised snapshot as rows, so the original can always
//! be re-read and a snapshot can be rebuilt without it. See `schema.rs`.

pub mod db;
pub mod schema;
pub mod verify;

use crate::adapters::InputFormat;
use crate::model::{
    Deprecation, Kind, Origin, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype,
    Symbol, TypeParam, TypeRef, Unresolved, Visibility,
};
use anyhow::{Context, Result, bail};
use rusqlite::{Connection, Transaction};
use schema::{SnapshotExtra, SymbolWord};
use sea_query::{Expr, ExprTrait, Func, Order, Query, SelectStatement, UnionType};
use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
#[cfg(test)]
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::path::Path;

/// One verbatim input of an import.
#[derive(Debug, Clone, PartialEq)]
pub struct RawInput {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// A revision's header and its raw inputs.
#[derive(Debug, Clone)]
pub struct Revision {
    pub language: String,
    pub format: InputFormat,
    pub tool: String,
    pub created_at: String,
    pub sha256: String,
    pub inputs: Vec<RawInput>,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
        Self::init(conn)
    }

    pub fn in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        schema::create(&conn)?;
        Ok(Store { conn })
    }

    /// Stores the raw inputs and every row of the snapshot; returns the new revision id.
    pub fn put(
        &mut self,
        snapshot: &Snapshot,
        format: InputFormat,
        inputs: &[RawInput],
    ) -> Result<i64> {
        let blob: Vec<u8> = inputs
            .iter()
            .flat_map(|i| i.bytes.iter().copied())
            .collect();
        let names: Vec<&str> = inputs.iter().map(|i| i.name.as_str()).collect();
        let lengths: Vec<usize> = inputs.iter().map(|i| i.bytes.len()).collect();
        let tx = self.conn.transaction()?;
        db::exec(
            &tx,
            Query::insert()
                .into_table(schema::Revision::Table)
                .columns([
                    schema::Revision::Language,
                    schema::Revision::SourceFormat,
                    schema::Revision::Tool,
                    schema::Revision::CreatedAt,
                    schema::Revision::Sha256,
                    schema::Revision::RawBlob,
                    schema::Revision::InputNames,
                    schema::Revision::InputLengths,
                    schema::Revision::Package,
                    schema::Revision::SchemaVersion,
                    schema::Revision::ToolVersion,
                    schema::Revision::FormatVersion,
                ])
                .values_panic([
                    snapshot.language.clone().into(),
                    format_text(format).into(),
                    snapshot.source.tool.clone().into(),
                    now_utc().into(),
                    sha256_hex(&blob).into(),
                    blob.into(),
                    serde_json::to_string(&names)?.into(),
                    serde_json::to_string(&lengths)?.into(),
                    snapshot.package.clone().into(),
                    snapshot.schema_version.into(),
                    snapshot.source.tool_version.clone().into(),
                    snapshot.source.format_version.clone().into(),
                ]),
        )?;
        let rev = tx.last_insert_rowid();
        let mut next_ref = 0i64;
        for (pos, s) in snapshot.symbols.iter().enumerate() {
            write_symbol(&tx, rev, pos as i64, s, &mut next_ref)?;
        }
        for (pos, u) in snapshot.unresolved.iter().enumerate() {
            db::exec(
                &tx,
                Query::insert()
                    .into_table(schema::Unresolved::Table)
                    .columns([
                        schema::Unresolved::RevisionId,
                        schema::Unresolved::Position,
                        schema::Unresolved::Symbol,
                        schema::Unresolved::Reason,
                    ])
                    .values_panic([
                        rev.into(),
                        (pos as i64).into(),
                        u.symbol.clone().into(),
                        u.reason.clone().into(),
                    ]),
            )?;
        }
        for (key, value) in top_level_scalars(format, inputs) {
            db::exec(
                &tx,
                Query::insert()
                    .into_table(SnapshotExtra::Table)
                    .columns([
                        SnapshotExtra::RevisionId,
                        SnapshotExtra::Key,
                        SnapshotExtra::Value,
                    ])
                    .values_panic([
                        rev.into(),
                        key.into(),
                        serde_json::to_string(&value)?.into(),
                    ]),
            )?;
        }
        tx.commit()?;
        Ok(rev)
    }

    #[cfg(test)]
    pub fn extras(&self, revision: i64) -> Result<BTreeMap<String, serde_json::Value>> {
        let rows = db::fetch(
            &self.conn,
            Query::select()
                .columns([SnapshotExtra::Key, SnapshotExtra::Value])
                .from(SnapshotExtra::Table)
                .and_where(Expr::col(SnapshotExtra::RevisionId).eq(revision))
                .order_by(SnapshotExtra::Key, Order::Asc),
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )?;
        let mut out = BTreeMap::new();
        for (k, v) in rows {
            out.insert(k, serde_json::from_str(&v)?);
        }
        Ok(out)
    }

    /// `latest` or a numeric id, checked to exist.
    pub fn resolve(&self, revision: &str) -> Result<i64> {
        let latest: Option<i64> = db::fetch_one(
            &self.conn,
            Query::select()
                .expr(Func::max(Expr::col(schema::Revision::Id)))
                .from(schema::Revision::Table),
            |r| r.get(0),
        )?
        .flatten();
        let id = if revision == "latest" {
            latest.context("the store has no revisions")?
        } else {
            revision
                .parse::<i64>()
                .with_context(|| format!("revision must be a number or `latest`: {revision}"))?
        };
        self.revision(id)?;
        Ok(id)
    }

    pub fn revision(&self, id: i64) -> Result<Revision> {
        let row = db::fetch_one(
            &self.conn,
            Query::select()
                .columns([
                    schema::Revision::Language,
                    schema::Revision::SourceFormat,
                    schema::Revision::Tool,
                    schema::Revision::CreatedAt,
                    schema::Revision::Sha256,
                    schema::Revision::RawBlob,
                    schema::Revision::InputNames,
                    schema::Revision::InputLengths,
                ])
                .from(schema::Revision::Table)
                .and_where(Expr::col(schema::Revision::Id).eq(id)),
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, Vec<u8>>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, String>(7)?,
                ))
            },
        )?;
        let Some((language, format, tool, created_at, sha256, blob, names, lengths)) = row else {
            bail!("no revision {id} in the store");
        };
        let names: Vec<String> = serde_json::from_str(&names)?;
        let lengths: Vec<usize> = serde_json::from_str(&lengths)?;
        let mut inputs = Vec::new();
        let mut at = 0;
        for (name, len) in names.into_iter().zip(lengths) {
            let bytes = blob
                .get(at..at + len)
                .context("raw blob is shorter than its recorded input lengths")?
                .to_vec();
            at += len;
            inputs.push(RawInput { name, bytes });
        }
        Ok(Revision {
            language,
            format: InputFormat::parse(&format)?,
            tool,
            created_at,
            sha256,
            inputs,
        })
    }

    /// Rebuilds the snapshot of a revision from its rows (the raw blob is not read).
    pub fn snapshot(&self, id: i64) -> Result<Snapshot> {
        let (language, package, schema_version, tool, tool_version, format_version) =
            db::fetch_one(
                &self.conn,
                Query::select()
                    .columns([
                        schema::Revision::Language,
                        schema::Revision::Package,
                        schema::Revision::SchemaVersion,
                        schema::Revision::Tool,
                        schema::Revision::ToolVersion,
                        schema::Revision::FormatVersion,
                    ])
                    .from(schema::Revision::Table)
                    .and_where(Expr::col(schema::Revision::Id).eq(id)),
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, u32>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, Option<String>>(4)?,
                        r.get::<_, Option<String>>(5)?,
                    ))
                },
            )?
            .with_context(|| format!("no revision {id} in the store"))?;
        let mut symbols = self.read_symbols(id)?;
        self.read_words(id, &mut symbols)?;
        self.read_type_params(id, &mut symbols)?;
        self.read_params(id, &mut symbols)?;
        self.read_type_refs(id, &mut symbols)?;
        let unresolved = db::fetch(
            &self.conn,
            Query::select()
                .columns([schema::Unresolved::Symbol, schema::Unresolved::Reason])
                .from(schema::Unresolved::Table)
                .and_where(Expr::col(schema::Unresolved::RevisionId).eq(id))
                .order_by(schema::Unresolved::Position, Order::Asc),
            |r| {
                Ok(Unresolved {
                    symbol: r.get(0)?,
                    reason: r.get(1)?,
                })
            },
        )?;
        Ok(Snapshot {
            schema_version,
            language,
            package,
            source: SourceInfo {
                tool,
                tool_version,
                format_version,
            },
            symbols,
            unresolved,
        })
    }

    fn read_symbols(&self, id: i64) -> Result<Vec<Symbol>> {
        let rows = db::fetch(&self.conn, &sel_symbols(id), |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, bool>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, Option<String>>(7)?,
                r.get::<_, bool>(8)?,
                r.get::<_, bool>(9)?,
                r.get::<_, Option<String>>(10)?,
                r.get::<_, Option<String>>(11)?,
                r.get::<_, bool>(12)?,
                r.get::<_, Option<String>>(13)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (
                sid,
                kind,
                vis,
                name,
                parent,
                internal,
                docs,
                value,
                has_sig,
                dep,
                msg,
                since,
                rm,
                extra,
            ) = row;
            let mut s = Symbol::new(sid, from_text::<Kind>(&kind)?, name);
            s.visibility = from_text::<Visibility>(&vis)?;
            s.parent = parent;
            s.internal = internal;
            s.docs = docs;
            s.value = value;
            if has_sig {
                s.signature = Some(Signature {
                    params: vec![],
                    returns: None,
                    throws: vec![],
                });
            }
            if dep {
                s.deprecated = Some(Deprecation {
                    message: msg,
                    since,
                    for_removal: rm,
                });
            }
            if let Some(e) = extra {
                s.ext = serde_json::from_str(&e)?;
            }
            out.push(s);
        }
        Ok(out)
    }

    fn read_words(&self, id: i64, symbols: &mut [Symbol]) -> Result<()> {
        let rows = db::fetch(&self.conn, &sel_words(id), |r| {
            Ok((
                r.get::<_, i64>(0)? as usize,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?;
        for row in rows {
            let (pos, kind, text) = row;
            let s = symbols.get_mut(pos).context("word of an unknown symbol")?;
            if kind == "modifier" {
                s.modifiers.push(text);
            } else {
                s.annotations.push(text);
            }
        }
        Ok(())
    }

    fn read_type_params(&self, id: i64, symbols: &mut [Symbol]) -> Result<()> {
        let rows = db::fetch(&self.conn, &sel_type_params(id), |r| {
            Ok((
                r.get::<_, i64>(0)? as usize,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
            ))
        })?;
        for row in rows {
            let (pos, name, variance) = row;
            let s = symbols
                .get_mut(pos)
                .context("type parameter of an unknown symbol")?;
            s.type_params.push(TypeParam {
                name,
                bounds: vec![],
                variance,
                default: None,
            });
        }
        Ok(())
    }

    fn read_params(&self, id: i64, symbols: &mut [Symbol]) -> Result<()> {
        let rows = db::fetch(&self.conn, &sel_params(id), |r| {
            Ok((
                r.get::<_, i64>(0)? as usize,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, bool>(3)?,
                r.get::<_, Option<String>>(4)?,
            ))
        })?;
        for row in rows {
            let (pos, name, kind, optional, default) = row;
            let sig = symbols
                .get_mut(pos)
                .and_then(|s| s.signature.as_mut())
                .context("parameter of a symbol without a signature")?;
            sig.params.push(Param {
                name,
                kind: from_text::<ParamKind>(&kind)?,
                ty: None,
                optional,
                default,
            });
        }
        Ok(())
    }

    fn read_type_refs(&self, id: i64, symbols: &mut [Symbol]) -> Result<()> {
        struct Row {
            symbol_pos: usize,
            role: String,
            slot: usize,
            label: Option<String>,
            ty: TypeRef,
        }
        let rows = db::fetch(&self.conn, &sel_type_refs(id), |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)? as usize,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)? as usize,
                r.get::<_, Option<i64>>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(8)?,
                r.get::<_, Option<String>>(9)?,
                r.get::<_, Option<bool>>(10)?,
            ))
        })?;
        let mut flat: Vec<(i64, Option<i64>, Row)> = Vec::new();
        for row in rows {
            let (ref_id, symbol_pos, role, slot, parent, label, text, origin, target, nullable) =
                row;
            flat.push((
                ref_id,
                parent,
                Row {
                    symbol_pos,
                    role,
                    slot,
                    label,
                    ty: TypeRef {
                        text,
                        origin: from_text::<Origin>(&origin)?,
                        target,
                        args: vec![],
                        nullable,
                    },
                },
            ));
        }
        // Children have larger ref ids than their parent, so folding from the back finishes
        // every subtree before it is attached.
        let mut by_id: HashMap<i64, usize> = HashMap::new();
        for (i, (rid, _, _)) in flat.iter().enumerate() {
            by_id.insert(*rid, i);
        }
        let mut done: Vec<Option<Row>> = Vec::new();
        let mut parents: Vec<Option<i64>> = Vec::new();
        for (_, p, row) in flat {
            parents.push(p);
            done.push(Some(row));
        }
        for i in (0..done.len()).rev() {
            if let Some(p) = parents[i] {
                let child = done[i].take().context("type ref consumed twice")?;
                let pi = *by_id.get(&p).context("type argument of an unknown type")?;
                done[pi]
                    .as_mut()
                    .context("type argument attached to a consumed parent")?
                    .ty
                    .args
                    .insert(0, child.ty);
            }
        }
        for row in done.into_iter().flatten() {
            let s = symbols
                .get_mut(row.symbol_pos)
                .context("type of an unknown symbol")?;
            match row.role.as_str() {
                "ty" => s.ty = Some(row.ty),
                "supertype" => s.supertypes.push(Supertype {
                    relation: row.label.unwrap_or_default(),
                    ty: row.ty,
                }),
                "bound" => s
                    .type_params
                    .get_mut(row.slot)
                    .context("bound of an unknown type parameter")?
                    .bounds
                    .push(row.ty),
                "default" => {
                    s.type_params
                        .get_mut(row.slot)
                        .context("default of an unknown type parameter")?
                        .default = Some(row.ty)
                }
                role @ ("param" | "return" | "throw") => {
                    let sig = s
                        .signature
                        .as_mut()
                        .context("signature type of a symbol without a signature")?;
                    match role {
                        "return" => sig.returns = Some(row.ty),
                        "throw" => sig.throws.push(row.ty),
                        _ => {
                            sig.params
                                .get_mut(row.slot)
                                .context("type of an unknown parameter")?
                                .ty = Some(row.ty)
                        }
                    }
                }
                other => bail!("unknown type_ref role {other}"),
            }
        }
        Ok(())
    }

    /// Every stored text value of a revision (columns and extras), for the losslessness audit.
    pub fn values(&self, revision: i64) -> Result<Vec<String>> {
        let rows = db::fetch(&self.conn, &sel_values(revision), |r| {
            r.get::<_, Option<String>>(0)
        })?;
        Ok(rows.into_iter().flatten().collect())
    }
}

/// Snapshot-level extras: the scalar top-level keys of each JSON input (the format marker,
/// versions, names), which have no symbol to hang on. With several inputs the key is
/// prefixed by the input's position. Keys of nested content stay in the raw blob.
fn top_level_scalars(format: InputFormat, inputs: &[RawInput]) -> Vec<(String, serde_json::Value)> {
    let mut out = Vec::new();
    if format != InputFormat::Json {
        return out;
    }
    for (i, input) in inputs.iter().enumerate() {
        let Ok(serde_json::Value::Object(map)) = serde_json::from_slice(&input.bytes) else {
            continue;
        };
        for (k, v) in map {
            if v.is_array() || v.is_object() || v.is_null() {
                continue;
            }
            let key = if inputs.len() == 1 {
                k
            } else {
                format!("{i}.{k}")
            };
            out.push((key, v));
        }
    }
    out
}

fn write_symbol(
    tx: &Transaction,
    rev: i64,
    pos: i64,
    s: &Symbol,
    next_ref: &mut i64,
) -> Result<()> {
    let dep = s.deprecated.as_ref();
    let extra = (!s.ext.is_empty())
        .then(|| serde_json::to_string(&s.ext))
        .transpose()?;
    db::exec(
        tx,
        Query::insert()
            .into_table(schema::Symbol::Table)
            .columns([
                schema::Symbol::RevisionId,
                schema::Symbol::Position,
                schema::Symbol::Id,
                schema::Symbol::Kind,
                schema::Symbol::Visibility,
                schema::Symbol::Name,
                schema::Symbol::Parent,
                schema::Symbol::Internal,
                schema::Symbol::Docs,
                schema::Symbol::Value,
                schema::Symbol::HasSignature,
                schema::Symbol::Deprecated,
                schema::Symbol::DeprecatedMessage,
                schema::Symbol::DeprecatedSince,
                schema::Symbol::DeprecatedForRemoval,
                schema::Symbol::ExtraJson,
            ])
            .values_panic([
                rev.into(),
                pos.into(),
                s.id.clone().into(),
                to_text(&s.kind)?.into(),
                to_text(&s.visibility)?.into(),
                s.name.clone().into(),
                s.parent.clone().into(),
                s.internal.into(),
                s.docs.clone().into(),
                s.value.clone().into(),
                s.signature.is_some().into(),
                dep.is_some().into(),
                dep.and_then(|d| d.message.clone()).into(),
                dep.and_then(|d| d.since.clone()).into(),
                dep.is_some_and(|d| d.for_removal).into(),
                extra.into(),
            ]),
    )?;
    for (kind, words) in [("modifier", &s.modifiers), ("annotation", &s.annotations)] {
        for (i, w) in words.iter().enumerate() {
            db::exec(
                tx,
                Query::insert()
                    .into_table(SymbolWord::Table)
                    .columns([
                        SymbolWord::RevisionId,
                        SymbolWord::SymbolPos,
                        SymbolWord::Owner,
                        SymbolWord::Kind,
                        SymbolWord::Position,
                        SymbolWord::Text,
                    ])
                    .values_panic([
                        rev.into(),
                        pos.into(),
                        s.id.clone().into(),
                        kind.into(),
                        (i as i64).into(),
                        w.clone().into(),
                    ]),
            )?;
        }
    }
    let mut ctx = TypeCtx {
        tx,
        rev,
        pos,
        owner: &s.id,
        next_ref,
    };
    if let Some(t) = &s.ty {
        ctx.write("ty", 0, 0, None, t)?;
    }
    for (slot, tp) in s.type_params.iter().enumerate() {
        db::exec(
            tx,
            Query::insert()
                .into_table(schema::TypeParam::Table)
                .columns([
                    schema::TypeParam::RevisionId,
                    schema::TypeParam::SymbolPos,
                    schema::TypeParam::Owner,
                    schema::TypeParam::Position,
                    schema::TypeParam::Name,
                    schema::TypeParam::Variance,
                ])
                .values_panic([
                    rev.into(),
                    pos.into(),
                    s.id.clone().into(),
                    (slot as i64).into(),
                    tp.name.clone().into(),
                    tp.variance.clone().into(),
                ]),
        )?;
        for (i, b) in tp.bounds.iter().enumerate() {
            ctx.write("bound", slot, i, None, b)?;
        }
        if let Some(d) = &tp.default {
            ctx.write("default", slot, 0, None, d)?;
        }
    }
    for (slot, st) in s.supertypes.iter().enumerate() {
        ctx.write("supertype", slot, 0, Some(&st.relation), &st.ty)?;
    }
    if let Some(sig) = &s.signature {
        for (slot, p) in sig.params.iter().enumerate() {
            db::exec(
                tx,
                Query::insert()
                    .into_table(schema::Param::Table)
                    .columns([
                        schema::Param::RevisionId,
                        schema::Param::SymbolPos,
                        schema::Param::Owner,
                        schema::Param::Position,
                        schema::Param::Name,
                        schema::Param::Kind,
                        schema::Param::Optional,
                        schema::Param::DefaultValue,
                    ])
                    .values_panic([
                        rev.into(),
                        pos.into(),
                        s.id.clone().into(),
                        (slot as i64).into(),
                        p.name.clone().into(),
                        to_text(&p.kind)?.into(),
                        p.optional.into(),
                        p.default.clone().into(),
                    ]),
            )?;
            if let Some(t) = &p.ty {
                ctx.write("param", slot, 0, None, t)?;
            }
        }
        if let Some(r) = &sig.returns {
            ctx.write("return", 0, 0, None, r)?;
        }
        for (i, t) in sig.throws.iter().enumerate() {
            ctx.write("throw", 0, i, None, t)?;
        }
    }
    Ok(())
}

struct TypeCtx<'a> {
    tx: &'a Transaction<'a>,
    rev: i64,
    pos: i64,
    owner: &'a str,
    next_ref: &'a mut i64,
}

impl TypeCtx<'_> {
    fn write(
        &mut self,
        role: &str,
        slot: usize,
        position: usize,
        label: Option<&str>,
        t: &TypeRef,
    ) -> Result<()> {
        self.node(role, slot as i64, position as i64, None, label, t)
    }

    fn node(
        &mut self,
        role: &str,
        slot: i64,
        position: i64,
        parent: Option<i64>,
        label: Option<&str>,
        t: &TypeRef,
    ) -> Result<()> {
        let id = *self.next_ref;
        *self.next_ref += 1;
        db::exec(
            self.tx,
            Query::insert()
                .into_table(schema::TypeRef::Table)
                .columns([
                    schema::TypeRef::RevisionId,
                    schema::TypeRef::RefId,
                    schema::TypeRef::SymbolPos,
                    schema::TypeRef::Owner,
                    schema::TypeRef::Role,
                    schema::TypeRef::Slot,
                    schema::TypeRef::Position,
                    schema::TypeRef::ParentRef,
                    schema::TypeRef::Label,
                    schema::TypeRef::Text,
                    schema::TypeRef::Origin,
                    schema::TypeRef::Target,
                    schema::TypeRef::Nullable,
                    schema::TypeRef::ExtraJson,
                ])
                .values_panic([
                    self.rev.into(),
                    id.into(),
                    self.pos.into(),
                    self.owner.into(),
                    role.into(),
                    slot.into(),
                    position.into(),
                    parent.into(),
                    label.into(),
                    t.text.clone().into(),
                    to_text(&t.origin)?.into(),
                    t.target.clone().into(),
                    t.nullable.into(),
                    Option::<String>::None.into(),
                ]),
        )?;
        for (i, a) in t.args.iter().enumerate() {
            self.node("arg", slot, i as i64, Some(id), None, a)?;
        }
        Ok(())
    }
}

fn to_text<T: Serialize>(v: &T) -> Result<String> {
    match serde_json::to_value(v)? {
        serde_json::Value::String(s) => Ok(s),
        other => bail!("enum did not serialise to a string: {other}"),
    }
}

fn from_text<T: DeserializeOwned>(s: &str) -> Result<T> {
    serde_json::from_value(serde_json::Value::String(s.to_string()))
        .with_context(|| format!("unknown stored value {s}"))
}

pub fn format_text(f: InputFormat) -> &'static str {
    match f {
        InputFormat::Json => "json",
        InputFormat::Html => "html",
        InputFormat::Xml => "xml",
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Current UTC time as `YYYY-MM-DDTHH:MM:SSZ`.
fn now_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    rfc3339(secs)
}

fn rfc3339(secs: i64) -> String {
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil-from-days (Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

fn for_revision<C: sea_query::Iden + 'static>(
    mut select: SelectStatement,
    col: C,
    revision: i64,
) -> SelectStatement {
    select.and_where(Expr::col(col).eq(revision));
    select
}

fn sel_symbols(rev: i64) -> SelectStatement {
    use schema::Symbol as T;
    let mut q = Query::select();
    q.columns([
        T::Id,
        T::Kind,
        T::Visibility,
        T::Name,
        T::Parent,
        T::Internal,
        T::Docs,
        T::Value,
        T::HasSignature,
        T::Deprecated,
        T::DeprecatedMessage,
        T::DeprecatedSince,
        T::DeprecatedForRemoval,
        T::ExtraJson,
    ])
    .from(T::Table)
    .order_by(T::Position, Order::Asc);
    for_revision(q, T::RevisionId, rev)
}

fn sel_type_refs(rev: i64) -> SelectStatement {
    use schema::TypeRef as T;
    let mut q = Query::select();
    q.columns([
        T::RefId,
        T::SymbolPos,
        T::Role,
        T::Slot,
        T::Position,
        T::ParentRef,
        T::Label,
        T::Text,
        T::Origin,
        T::Target,
        T::Nullable,
    ])
    .from(T::Table)
    .order_by(T::RefId, Order::Asc);
    for_revision(q, T::RevisionId, rev)
}

fn sel_params(rev: i64) -> SelectStatement {
    use schema::Param as T;
    let mut q = Query::select();
    q.columns([T::SymbolPos, T::Name, T::Kind, T::Optional, T::DefaultValue])
        .from(T::Table)
        .order_by(T::SymbolPos, Order::Asc)
        .order_by(T::Position, Order::Asc);
    for_revision(q, T::RevisionId, rev)
}

fn sel_type_params(rev: i64) -> SelectStatement {
    use schema::TypeParam as T;
    let mut q = Query::select();
    q.columns([T::SymbolPos, T::Name, T::Variance])
        .from(T::Table)
        .order_by(T::SymbolPos, Order::Asc)
        .order_by(T::Position, Order::Asc);
    for_revision(q, T::RevisionId, rev)
}

fn sel_words(rev: i64) -> SelectStatement {
    use schema::SymbolWord as T;
    let mut q = Query::select();
    q.columns([T::SymbolPos, T::Kind, T::Text])
        .from(T::Table)
        .order_by(T::SymbolPos, Order::Asc)
        .order_by(T::Kind, Order::Asc)
        .order_by(T::Position, Order::Asc);
    for_revision(q, T::RevisionId, rev)
}

/// Every text column of a revision, one distinct-union of single-column selects.
fn sel_values(rev: i64) -> SelectStatement {
    use schema::{Revision as R, Symbol as S, TypeParam as P, TypeRef as T};
    fn col<
        Tb: sea_query::Iden + 'static,
        K: sea_query::Iden + 'static,
        C: sea_query::Iden + 'static,
    >(
        table: Tb,
        key: K,
        column: C,
        rev: i64,
    ) -> SelectStatement {
        Query::select()
            .column(column)
            .from(table)
            .and_where(Expr::col(key).eq(rev))
            .to_owned()
    }
    let mut parts = vec![
        col(S::Table, S::RevisionId, S::Id, rev),
        col(S::Table, S::RevisionId, S::Name, rev),
        col(S::Table, S::RevisionId, S::Parent, rev),
        col(S::Table, S::RevisionId, S::Docs, rev),
        col(S::Table, S::RevisionId, S::Value, rev),
        col(S::Table, S::RevisionId, S::DeprecatedMessage, rev),
        col(S::Table, S::RevisionId, S::DeprecatedSince, rev),
        col(S::Table, S::RevisionId, S::ExtraJson, rev),
        col(T::Table, T::RevisionId, T::Text, rev),
        col(T::Table, T::RevisionId, T::Target, rev),
        col(T::Table, T::RevisionId, T::Label, rev),
        col(
            schema::Param::Table,
            schema::Param::RevisionId,
            schema::Param::Name,
            rev,
        ),
        col(
            schema::Param::Table,
            schema::Param::RevisionId,
            schema::Param::DefaultValue,
            rev,
        ),
        col(P::Table, P::RevisionId, P::Name, rev),
        col(P::Table, P::RevisionId, P::Variance, rev),
        col(
            SymbolWord::Table,
            SymbolWord::RevisionId,
            SymbolWord::Text,
            rev,
        ),
        col(
            schema::Unresolved::Table,
            schema::Unresolved::RevisionId,
            schema::Unresolved::Symbol,
            rev,
        ),
        col(
            schema::Unresolved::Table,
            schema::Unresolved::RevisionId,
            schema::Unresolved::Reason,
            rev,
        ),
        col(
            SnapshotExtra::Table,
            SnapshotExtra::RevisionId,
            SnapshotExtra::Value,
            rev,
        ),
        col(R::Table, R::Id, R::Package, rev),
        col(R::Table, R::Id, R::Tool, rev),
        col(R::Table, R::Id, R::ToolVersion, rev),
        col(R::Table, R::Id, R::FormatVersion, rev),
    ]
    .into_iter();
    let mut first = parts.next().expect("at least one column");
    for part in parts {
        first.union(UnionType::Distinct, part);
    }
    first
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot_files() -> Vec<std::path::PathBuf> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("languages");
        let mut v: Vec<_> = std::fs::read_dir(root)
            .unwrap()
            .flat_map(|lang| {
                std::fs::read_dir(lang.unwrap().path().join("fixtures/snapshots"))
                    .into_iter()
                    .flatten()
            })
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        v.sort();
        v
    }

    #[test]
    fn sha256_matches_known_vectors() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn timestamps_are_rfc3339_utc() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(1_709_210_096), "2024-02-29T12:34:56Z");
    }

    #[test]
    fn every_snapshot_round_trips_through_the_rows() {
        let mut checked = 0;
        for p in snapshot_files() {
            let text = std::fs::read_to_string(&p).unwrap();
            let Ok(snap) = serde_json::from_str::<Snapshot>(&text) else {
                continue;
            };
            let mut store = Store::in_memory().unwrap();
            let raw = RawInput {
                name: "x.json".into(),
                bytes: text.into_bytes(),
            };
            let id = store.put(&snap, InputFormat::Json, &[raw]).unwrap();
            assert_eq!(store.snapshot(id).unwrap(), snap, "{}", p.display());
            checked += 1;
        }
        assert!(checked >= 10, "only {checked} snapshots checked");
    }

    #[test]
    fn raw_inputs_come_back_byte_equal_and_split_again() {
        let snap = crate::adapters::adapt(
            "java",
            include_str!("../../languages/java/fixtures/samples/leakdemo.json"),
        )
        .unwrap();
        let inputs = vec![
            RawInput {
                name: "a.json".into(),
                bytes: vec![0, 159, 146, 150],
            },
            RawInput {
                name: "b.json".into(),
                bytes: b"{}".to_vec(),
            },
        ];
        let mut store = Store::in_memory().unwrap();
        let id = store.put(&snap, InputFormat::Json, &inputs).unwrap();
        let rev = store.revision(id).unwrap();
        assert_eq!(rev.inputs, inputs);
        assert_eq!(rev.sha256.len(), 64);
        assert_eq!(store.resolve("latest").unwrap(), id);
        assert!(store.resolve("99").is_err());
        assert!(store.resolve("nope").is_err());
    }

    #[test]
    fn revisions_are_kept_apart() {
        let snap = crate::adapters::adapt(
            "java",
            include_str!("../../languages/java/fixtures/samples/leakdemo.json"),
        )
        .unwrap();
        let mut store = Store::in_memory().unwrap();
        let a = store.put(&snap, InputFormat::Json, &[]).unwrap();
        let mut smaller = snap.clone();
        smaller.symbols.truncate(1);
        let b = store.put(&smaller, InputFormat::Json, &[]).unwrap();
        assert_eq!(store.snapshot(a).unwrap(), snap);
        assert_eq!(store.snapshot(b).unwrap(), smaller);
        assert_eq!(store.resolve("latest").unwrap(), b);
    }

    #[test]
    fn scalar_top_level_keys_become_snapshot_extras() {
        let snap = crate::adapters::adapt(
            "java",
            include_str!("../../languages/java/fixtures/samples/leakdemo.json"),
        )
        .unwrap();
        let mut store = Store::in_memory().unwrap();
        let id = store.put(&snap, InputFormat::Json, &[]).unwrap();
        assert_eq!(
            store.extras(id).unwrap().len(),
            0,
            "no raw input, no extras"
        );
        let raw = RawInput {
            name: "x.json".into(),
            bytes: br#"{"format":"x/1","n":3,"list":[1],"o":{}}"#.to_vec(),
        };
        let id = store.put(&snap, InputFormat::Json, &[raw]).unwrap();
        let extras = store.extras(id).unwrap();
        assert_eq!(extras.keys().collect::<Vec<_>>(), ["format", "n"]);
        assert_eq!(extras["n"], 3);
    }
}
