use super::Store;
use super::type_refs::{Row, nest_type_refs};
use crate::model::{Supertype, Symbol};
use anyhow::{Context, Result, bail};

impl Store {
    pub(super) fn read_type_refs(&self, id: i64, symbols: &mut [Symbol]) -> Result<()> {
        let done = nest_type_refs(&self.conn, id)?;
        apply_type_refs(symbols, done)
    }
}

fn apply_type_refs(symbols: &mut [Symbol], done: Vec<Option<Row>>) -> Result<()> {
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
