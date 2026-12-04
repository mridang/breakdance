//! The members a declaration page lists in its summary sections, as entries of their kinds.

use super::context::Context;
use super::decl_page::DeclPage;
use super::member_kind::MemberKind;
use super::summary::Summary;
use crate::base::html::Entry;
use crate::languages::dart::package::{Kind, Sig};

impl<'a> DeclPage<'a> {
    /// The members of every summary section of the declaration, in row order.
    pub(super) fn members(&self, cx: &mut Context) -> Vec<Entry<Sig>> {
        let mut out = vec![];
        let is_enum = self.kind() == Kind::Enum;
        for section in Summary::all(self.node()) {
            let Some(sec) = section.id() else { continue };
            for row in section.rows() {
                let Some((m, e)) = row.member(sec, self.name(), cx) else {
                    continue;
                };
                let enum_value = is_enum
                    && m == MemberKind::Constant
                    && e.sig.ty.as_deref() == Some(self.name());
                place_member(&mut out, m, e, enum_value);
            }
        }
        out
    }
}

/// Files one member: a getter-and-setter row also yields its setter, ahead of the getter.
fn place_member(out: &mut Vec<Entry<Sig>>, m: MemberKind, mut e: Entry<Sig>, enum_value: bool) {
    if m == MemberKind::Pair {
        out.push(MemberKind::pair_setter(&e));
    }
    let kind = m.declaration_kind(enum_value);
    if kind == Kind::EnumConstant {
        e = MemberKind::enum_constant(&e);
    } else {
        e.sig.kind = kind;
    }
    out.push(e);
}
