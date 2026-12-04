//! Fills the entry of a member: the docs, badges and type parameters every member shares, and the
//! shape of a setter.

use super::doc_lines::DocLines;
use super::member_kind::MemberKind;
use super::row::Row;
use super::signature::Signature;
use super::source_text::SourceText;
use crate::base::html::Entry;
use crate::languages::dart::package::{Kind, Param, ParamKind, Sig, TypeParam};

impl<'a> Row<'a> {
    /// Adds what every member shares: its docs, deprecation, annotations, type parameters and the
    /// static and abstract badges.
    pub(super) fn fill_common(
        &self,
        e: &mut Entry<Sig>,
        feats: &[String],
        generic: Option<Signature<'a>>,
        is_static: bool,
    ) {
        e.docs = self.summary().map(|d| DocLines::new(&d).render());
        e.sig.deprecated = self.is_deprecated() || feats.iter().any(|f| f == "deprecated");
        e.labels = feats
            .iter()
            .filter(|f| matches!(f.as_str(), "protected" | "visibleForTesting" | "internal"))
            .cloned()
            .collect();
        if let Some(g) = generic {
            e.sig.type_params = TypeParam::read_in(&g.node(), ".type-parameter");
        }
        e.sig.flags.is_static = is_static;
        e.sig.flags.is_abstract = feats.iter().any(|f| f == "abstract");
    }

    /// Fills the one parameter of a setter, named by its declaration when one is known and typed by
    /// the setter's arrow.
    pub(super) fn fill_setter(
        &self,
        e: &mut Entry<Sig>,
        decl: Option<&str>,
        name: &str,
        arrow: Option<&str>,
    ) {
        let pname = decl
            .and_then(|d| SourceText::new(d).setter_param(name))
            .unwrap_or_else(|| "value".to_string());
        e.sig.params = Some(vec![Param {
            name: pname,
            kind: ParamKind::RequiredPositional,
            ty: arrow.map(String::from),
            default: None,
        }]);
    }
}

impl MemberKind {
    /// The setter that a getter-and-setter row declares: the getter's type, one parameter.
    pub(crate) fn pair_setter(getter: &Entry<Sig>) -> Entry<Sig> {
        let mut e = Kind::Setter.entry(&getter.name);
        e.sig.params = Some(vec![Param {
            name: "value".into(),
            kind: ParamKind::RequiredPositional,
            ty: getter.sig.returns.clone(),
            default: None,
        }]);
        e.sig.flags.is_static = getter.sig.flags.is_static;
        e.sig.declared_in = getter.sig.declared_in.clone();
        e
    }

    /// The enum constant a row of an enum's values becomes: its name, docs, labels and deprecation.
    pub(crate) fn enum_constant(m: &Entry<Sig>) -> Entry<Sig> {
        let mut e = Kind::EnumConstant.entry(&m.name);
        e.docs = m.docs.clone();
        e.labels = m.labels.clone();
        e.sig.deprecated = m.sig.deprecated;
        e
    }
}
