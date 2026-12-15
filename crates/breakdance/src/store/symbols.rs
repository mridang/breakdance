use super::Store;
use super::db;
use super::select::*;
use super::text::from_text;
use crate::model::{Deprecation, Kind, Location, Signature, Symbol, Visibility};
use anyhow::Result;

impl Store {
    pub(super) fn read_symbols(&self, id: i64) -> Result<Vec<Symbol>> {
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
                r.get::<_, Option<String>>(14)?,
                r.get::<_, Option<u32>>(15)?,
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
                file,
                line,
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
            s.location = file.map(|file| Location {
                linked: false,
                file,
                line,
            });
            if let Some(e) = extra {
                s.ext = serde_json::from_str(&e)?;
            }
            out.push(s);
        }
        Ok(out)
    }
}

#[cfg(test)]
#[path = "symbols.test.rs"]
mod tests;
