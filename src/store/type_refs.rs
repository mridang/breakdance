use super::db;
use super::select::sel_type_refs;
use super::text::from_text;
use crate::model::{Origin, TypeRef};
use anyhow::{Context, Result};
use rusqlite::Connection;
use std::collections::HashMap;

pub(super) struct Row {
    pub(super) symbol_pos: usize,
    pub(super) role: String,
    pub(super) slot: usize,
    pub(super) label: Option<String>,
    pub(super) ty: TypeRef,
}

pub(super) fn nest_type_refs(conn: &Connection, id: i64) -> Result<Vec<Option<Row>>> {
    let rows = db::fetch(conn, &sel_type_refs(id), |r| {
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
        let (ref_id, symbol_pos, role, slot, parent, label, text, origin, target, nullable) = row;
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

    Ok(done)
}
