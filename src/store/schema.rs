//! Typed schema of the persistent store: one revision per import. The raw input is kept
//! verbatim in `revision.raw_blob` (several inputs are concatenated in order; `input_lengths`
//! splits them again), and every fact of the normalised snapshot is a row, so a snapshot can be
//! rebuilt without the blob.
//!
//! `type_ref.role`: ty, param, return, throw, bound, default, supertype, arg. `owner` is the
//! symbol id and `symbol_pos` that symbol's position (ids may repeat within a snapshot); `slot`
//! is the index of the param / type parameter / supertype the row belongs to; `position` the
//! order among siblings; `parent_ref` the ref_id of the type this one is an argument of; `label`
//! the supertype relation. `symbol_word.kind` is modifier or annotation.

use super::db;
use rusqlite::Connection;
use sea_query::{
    ColumnDef, Expr, ExprTrait, ForeignKey, ForeignKeyCreateStatement, Iden, Index,
    IndexCreateStatement, Table,
};

#[derive(Iden, Clone, Copy)]
pub enum Revision {
    Table,
    Id,
    Language,
    SourceFormat,
    Tool,
    CreatedAt,
    #[iden = "sha256"]
    Sha256,
    RawBlob,
    InputNames,
    InputLengths,
    Package,
    SchemaVersion,
    ToolVersion,
    FormatVersion,
}

#[derive(Iden, Clone, Copy)]
pub enum Symbol {
    Table,
    RevisionId,
    Position,
    Id,
    Kind,
    Visibility,
    Name,
    Parent,
    Internal,
    Docs,
    Value,
    HasSignature,
    Deprecated,
    DeprecatedMessage,
    DeprecatedSince,
    DeprecatedForRemoval,
    ExtraJson,
}

#[derive(Iden, Clone, Copy)]
pub enum TypeRef {
    Table,
    RevisionId,
    RefId,
    SymbolPos,
    Owner,
    Role,
    Slot,
    Position,
    ParentRef,
    Label,
    Text,
    Origin,
    Target,
    Nullable,
    ExtraJson,
}

#[derive(Iden, Clone, Copy)]
pub enum Param {
    Table,
    RevisionId,
    SymbolPos,
    Owner,
    Position,
    Name,
    Kind,
    Optional,
    DefaultValue,
}

#[derive(Iden, Clone, Copy)]
pub enum TypeParam {
    Table,
    RevisionId,
    SymbolPos,
    Owner,
    Position,
    Name,
    Variance,
}

#[derive(Iden, Clone, Copy)]
pub enum SymbolWord {
    Table,
    RevisionId,
    SymbolPos,
    Owner,
    Kind,
    Position,
    Text,
}

#[derive(Iden, Clone, Copy)]
pub enum Unresolved {
    Table,
    RevisionId,
    Position,
    Symbol,
    Reason,
}

#[derive(Iden, Clone, Copy)]
pub enum SnapshotExtra {
    Table,
    RevisionId,
    Key,
    Value,
}

/// Index names.
#[derive(Iden, Clone, Copy)]
enum Idx {
    RevisionSha,
    SymbolId,
    SymbolParent,
    TypeRefOwner,
    TypeRefParent,
    TypeRefTarget,
    TypeRefSymbol,
    ParamOwner,
    TypeParamOwner,
    SymbolWordOwner,
    UnresolvedSymbol,
}

fn revision_fk<T: Iden + 'static, C: Iden + 'static>(
    table: T,
    col: C,
) -> ForeignKeyCreateStatement {
    ForeignKey::create()
        .from(table, col)
        .to(Revision::Table, Revision::Id)
        .to_owned()
}

fn flag<C: Iden + Copy + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col)
        .integer()
        .not_null()
        .check(Expr::col(col).is_in([0, 1]))
        .to_owned()
}

fn int<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).integer().not_null().to_owned()
}

fn text<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).text().not_null().to_owned()
}

fn opt_text<C: Iden + 'static>(col: C) -> ColumnDef {
    ColumnDef::new(col).text().to_owned()
}

fn index(
    name: Idx,
    table: impl Iden + 'static,
    cols: &[&dyn Fn(&mut IndexCreateStatement)],
) -> IndexCreateStatement {
    let mut stmt = Index::create()
        .if_not_exists()
        .name(name.to_string())
        .table(table)
        .to_owned();
    for col in cols {
        col(&mut stmt);
    }
    stmt
}

/// Creates every table and index of the store (idempotent).
pub fn create(conn: &Connection) -> rusqlite::Result<()> {
    let revision = Table::create()
        .table(Revision::Table)
        .if_not_exists()
        .col(
            ColumnDef::new(Revision::Id)
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(text(Revision::Language))
        .col(
            ColumnDef::new(Revision::SourceFormat)
                .text()
                .not_null()
                .check(Expr::col(Revision::SourceFormat).is_in(["json", "html"])),
        )
        .col(text(Revision::Tool))
        .col(text(Revision::CreatedAt))
        .col(text(Revision::Sha256))
        .col(ColumnDef::new(Revision::RawBlob).blob().not_null())
        .col(text(Revision::InputNames))
        .col(text(Revision::InputLengths))
        .col(text(Revision::Package))
        .col(int(Revision::SchemaVersion))
        .col(opt_text(Revision::ToolVersion))
        .col(opt_text(Revision::FormatVersion))
        .to_owned();

    let symbol = Table::create()
        .table(Symbol::Table)
        .if_not_exists()
        .col(int(Symbol::RevisionId))
        .col(int(Symbol::Position))
        .col(text(Symbol::Id))
        .col(text(Symbol::Kind))
        .col(text(Symbol::Visibility))
        .col(text(Symbol::Name))
        .col(opt_text(Symbol::Parent))
        .col(flag(Symbol::Internal))
        .col(opt_text(Symbol::Docs))
        .col(opt_text(Symbol::Value))
        .col(flag(Symbol::HasSignature))
        .col(flag(Symbol::Deprecated))
        .col(opt_text(Symbol::DeprecatedMessage))
        .col(opt_text(Symbol::DeprecatedSince))
        .col(flag(Symbol::DeprecatedForRemoval))
        .col(opt_text(Symbol::ExtraJson))
        .primary_key(
            Index::create()
                .col(Symbol::RevisionId)
                .col(Symbol::Position),
        )
        .foreign_key(&mut revision_fk(Symbol::Table, Symbol::RevisionId))
        .to_owned();

    let type_ref = Table::create()
        .table(TypeRef::Table)
        .if_not_exists()
        .col(int(TypeRef::RevisionId))
        .col(int(TypeRef::RefId))
        .col(int(TypeRef::SymbolPos))
        .col(text(TypeRef::Owner))
        .col(text(TypeRef::Role))
        .col(int(TypeRef::Slot))
        .col(int(TypeRef::Position))
        .col(ColumnDef::new(TypeRef::ParentRef).integer())
        .col(opt_text(TypeRef::Label))
        .col(text(TypeRef::Text))
        .col(text(TypeRef::Origin))
        .col(opt_text(TypeRef::Target))
        .col(
            ColumnDef::new(TypeRef::Nullable)
                .integer()
                .check(Expr::col(TypeRef::Nullable).is_in([0, 1])),
        )
        .col(opt_text(TypeRef::ExtraJson))
        .primary_key(Index::create().col(TypeRef::RevisionId).col(TypeRef::RefId))
        .foreign_key(&mut revision_fk(TypeRef::Table, TypeRef::RevisionId))
        .to_owned();

    let param = Table::create()
        .table(Param::Table)
        .if_not_exists()
        .col(int(Param::RevisionId))
        .col(int(Param::SymbolPos))
        .col(text(Param::Owner))
        .col(int(Param::Position))
        .col(text(Param::Name))
        .col(text(Param::Kind))
        .col(flag(Param::Optional))
        .col(opt_text(Param::DefaultValue))
        .primary_key(
            Index::create()
                .col(Param::RevisionId)
                .col(Param::SymbolPos)
                .col(Param::Position),
        )
        .foreign_key(&mut revision_fk(Param::Table, Param::RevisionId))
        .to_owned();

    let type_param = Table::create()
        .table(TypeParam::Table)
        .if_not_exists()
        .col(int(TypeParam::RevisionId))
        .col(int(TypeParam::SymbolPos))
        .col(text(TypeParam::Owner))
        .col(int(TypeParam::Position))
        .col(text(TypeParam::Name))
        .col(opt_text(TypeParam::Variance))
        .primary_key(
            Index::create()
                .col(TypeParam::RevisionId)
                .col(TypeParam::SymbolPos)
                .col(TypeParam::Position),
        )
        .foreign_key(&mut revision_fk(TypeParam::Table, TypeParam::RevisionId))
        .to_owned();

    let symbol_word = Table::create()
        .table(SymbolWord::Table)
        .if_not_exists()
        .col(int(SymbolWord::RevisionId))
        .col(int(SymbolWord::SymbolPos))
        .col(text(SymbolWord::Owner))
        .col(
            ColumnDef::new(SymbolWord::Kind)
                .text()
                .not_null()
                .check(Expr::col(SymbolWord::Kind).is_in(["modifier", "annotation"])),
        )
        .col(int(SymbolWord::Position))
        .col(text(SymbolWord::Text))
        .primary_key(
            Index::create()
                .col(SymbolWord::RevisionId)
                .col(SymbolWord::SymbolPos)
                .col(SymbolWord::Kind)
                .col(SymbolWord::Position),
        )
        .foreign_key(&mut revision_fk(SymbolWord::Table, SymbolWord::RevisionId))
        .to_owned();

    let unresolved = Table::create()
        .table(Unresolved::Table)
        .if_not_exists()
        .col(int(Unresolved::RevisionId))
        .col(int(Unresolved::Position))
        .col(opt_text(Unresolved::Symbol))
        .col(text(Unresolved::Reason))
        .primary_key(
            Index::create()
                .col(Unresolved::RevisionId)
                .col(Unresolved::Position),
        )
        .foreign_key(&mut revision_fk(Unresolved::Table, Unresolved::RevisionId))
        .to_owned();

    let snapshot_extra = Table::create()
        .table(SnapshotExtra::Table)
        .if_not_exists()
        .col(int(SnapshotExtra::RevisionId))
        .col(text(SnapshotExtra::Key))
        .col(text(SnapshotExtra::Value))
        .primary_key(
            Index::create()
                .col(SnapshotExtra::RevisionId)
                .col(SnapshotExtra::Key),
        )
        .foreign_key(&mut revision_fk(
            SnapshotExtra::Table,
            SnapshotExtra::RevisionId,
        ))
        .to_owned();

    let indexes = [
        index(
            Idx::RevisionSha,
            Revision::Table,
            &[&|i| {
                i.col(Revision::Sha256);
            }],
        ),
        index(
            Idx::SymbolId,
            Symbol::Table,
            &[&|i| {
                i.col(Symbol::RevisionId).col(Symbol::Id);
            }],
        ),
        index(
            Idx::SymbolParent,
            Symbol::Table,
            &[&|i| {
                i.col(Symbol::RevisionId).col(Symbol::Parent);
            }],
        ),
        index(
            Idx::TypeRefOwner,
            TypeRef::Table,
            &[&|i| {
                i.col(TypeRef::RevisionId)
                    .col(TypeRef::Owner)
                    .col(TypeRef::Role);
            }],
        ),
        index(
            Idx::TypeRefParent,
            TypeRef::Table,
            &[&|i| {
                i.col(TypeRef::RevisionId).col(TypeRef::ParentRef);
            }],
        ),
        index(
            Idx::TypeRefTarget,
            TypeRef::Table,
            &[&|i| {
                i.col(TypeRef::RevisionId).col(TypeRef::Target);
            }],
        ),
        index(
            Idx::TypeRefSymbol,
            TypeRef::Table,
            &[&|i| {
                i.col(TypeRef::RevisionId).col(TypeRef::SymbolPos);
            }],
        ),
        index(
            Idx::ParamOwner,
            Param::Table,
            &[&|i| {
                i.col(Param::RevisionId).col(Param::Owner);
            }],
        ),
        index(
            Idx::TypeParamOwner,
            TypeParam::Table,
            &[&|i| {
                i.col(TypeParam::RevisionId).col(TypeParam::Owner);
            }],
        ),
        index(
            Idx::SymbolWordOwner,
            SymbolWord::Table,
            &[&|i| {
                i.col(SymbolWord::RevisionId).col(SymbolWord::Owner);
            }],
        ),
        index(
            Idx::UnresolvedSymbol,
            Unresolved::Table,
            &[&|i| {
                i.col(Unresolved::RevisionId).col(Unresolved::Symbol);
            }],
        ),
    ];

    db::create(conn, &revision)?;
    db::create(conn, &symbol)?;
    db::create(conn, &type_ref)?;
    db::create(conn, &param)?;
    db::create(conn, &type_param)?;
    db::create(conn, &symbol_word)?;
    db::create(conn, &unresolved)?;
    db::create(conn, &snapshot_extra)?;
    for index in &indexes {
        db::create(conn, index)?;
    }
    Ok(())
}
