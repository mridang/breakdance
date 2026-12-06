use super::RawInput;
use super::Revision;
use super::Store;
use super::db;
use super::schema;
use crate::adapters::InputFormat;
use anyhow::{Context, Result, bail};
use sea_query::{Expr, ExprTrait, Query};

impl Store {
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
}
