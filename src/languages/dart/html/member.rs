//! Reads one member row of a declaration or library page: its kind and its entry.

use super::context::Context;
use super::member_kind::MemberKind;
use super::member_routine::{Routine, fill_field};
use super::row::Row;
use super::source_text::SourceText;
use super::type_text::TypeText;
use crate::base::html::Entry;
use crate::languages::dart::package::{Kind, Sig};

impl<'a> Row<'a> {
    const RETURN_TYPE: &'static str = ".returntype";

    /// Reads the row as a member of `owner` in the section `sec`. A row that is inherited, or that
    /// an extension provides, belongs to another declaration and gives nothing.
    pub(crate) fn member(
        &self,
        sec: &str,
        owner: &str,
        cx: &mut Context,
    ) -> Option<(MemberKind, Entry<Sig>)> {
        if self.is_borrowed() {
            return None;
        }
        let feats = self.features();
        let shown = self.name()?.read();
        let (sig, generic) = self.signatures();
        let ret = self
            .dt
            .first(Self::RETURN_TYPE)
            .map(|r| TypeText::new(r).read(cx));
        let is_static = sec.starts_with("static") || feats.iter().any(|f| f == "static");
        let arrow_mark = sig.and_then(|s| s.text().chars().next());
        let decl = cx
            .member_decl
            .get(&(owner.to_string(), shown.clone()))
            .cloned();
        let declares_get = decl
            .as_deref()
            .is_some_and(|d| SourceText::new(d).declares("get", &shown));
        let kind = MemberKind::of(sec, &feats, arrow_mark, decl.is_some(), declares_get);
        let name = match kind {
            MemberKind::Constructor => self.id().rsplit('.').next().unwrap_or("new").to_string(),
            _ => shown.trim_start_matches("operator ").trim().to_string(),
        };
        let arrow = sig
            .filter(|_| {
                matches!(
                    kind,
                    MemberKind::Getter
                        | MemberKind::Setter
                        | MemberKind::Pair
                        | MemberKind::Field
                        | MemberKind::Constant
                )
            })
            .map(|s| TypeText::new(s.node()).read(cx))
            .filter(|t| !t.is_empty());
        let mut e = Kind::Member.entry(&name);
        self.fill_common(&mut e, &feats, generic, is_static);
        match kind {
            MemberKind::Setter => {
                self.fill_setter(&mut e, decl.as_deref(), &name, arrow.as_deref());
            }
            MemberKind::Constructor
            | MemberKind::Method
            | MemberKind::Getter
            | MemberKind::Pair => {
                let routine = Routine {
                    kind,
                    owner,
                    sig,
                    ret,
                    arrow,
                    feats: &feats,
                };
                routine.fill(&mut e, cx);
            }
            MemberKind::Field | MemberKind::Constant => fill_field(&mut e, kind, &feats, arrow),
        }
        Some((kind, e))
    }
}
