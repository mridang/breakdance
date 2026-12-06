use super::db;
use super::schema;
use super::text::to_text;
use crate::model::TypeRef;
use anyhow::Result;
use rusqlite::Transaction;
use sea_query::Query;

pub(super) struct TypeCtx<'a> {
    pub(super) tx: &'a Transaction<'a>,
    pub(super) rev: i64,
    pub(super) pos: i64,
    pub(super) owner: &'a str,
    pub(super) next_ref: &'a mut i64,
}

impl TypeCtx<'_> {
    pub(super) fn write(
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
