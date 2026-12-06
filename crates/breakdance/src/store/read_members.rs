use super::Store;
use super::db;
use super::select::*;
use super::text::from_text;
use crate::model::{Param, ParamKind, Symbol, TypeParam};
use anyhow::{Context, Result};

impl Store {
    pub(super) fn read_words(&self, id: i64, symbols: &mut [Symbol]) -> Result<()> {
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

    pub(super) fn read_type_params(&self, id: i64, symbols: &mut [Symbol]) -> Result<()> {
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

    pub(super) fn read_params(&self, id: i64, symbols: &mut [Symbol]) -> Result<()> {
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
}
