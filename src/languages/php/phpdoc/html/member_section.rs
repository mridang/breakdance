//! One member of a class page: a method, a property or a constant, read into its typed value.

use super::article::Article;
use super::member_kind::MemberKind;
use crate::languages::php::input::{ClassConst, ClassKind, Literal, Method, Prop, Ty};
use anyhow::{Context, Result};

/// One member article of a class page.
pub(crate) struct MemberSection<'a>(Article<'a>);

impl<'a> MemberSection<'a> {
    pub(crate) fn new(article: Article<'a>) -> Self {
        Self(article)
    }

    pub(crate) fn kind(&self) -> Option<MemberKind> {
        self.0.member_kind()
    }

    /// The visibility from the `-public`, `-protected` or `-private` token, `public` when none.
    fn visibility(&self) -> &'static str {
        ["public", "protected", "private"]
            .into_iter()
            .find(|v| self.0.has_token(v))
            .unwrap_or("public")
    }

    /// The member name. A member without a name is an error.
    fn name(&self) -> Result<String> {
        self.0.name().context("member without a name")
    }

    /// Whether the member is deprecated: a `deprecated` token on its element or a `deprecated`
    /// label.
    fn is_deprecated(&self) -> bool {
        self.0.token_deprecated() || self.0.labelled_deprecated()
    }

    /// The method, of a class of `kind`. An interface method is abstract, and a constructor has no
    /// declared return type, because phpDocumentor prints `mixed` where none is declared.
    pub(crate) fn method(&self, kind: ClassKind) -> Result<Method> {
        let name = self.name()?;
        let sig = self.0.signature();
        let ret = if name == "__construct" {
            None
        } else {
            sig.response_type().and_then(|r| r.ty())
        };
        Ok(Method {
            visibility: self.visibility().into(),
            is_static: sig.has_word("static"),
            is_abstract: sig.has_word("abstract") || kind == ClassKind::Interface,
            is_final: sig.has_word("final"),
            return_type: ret,
            parameters: sig.params(),
            doc_comment: self.0.summary().doc_comment(),
            deprecated: self.is_deprecated(),
            line: self.0.found_in().line(),
            name,
        })
    }

    /// The property. Its type is not read: the page shows one type for a property, which is its
    /// native type, its `@var` type or `mixed`, and the page does not say which.
    pub(crate) fn property(&self) -> Result<Prop> {
        let sig = self.0.signature();
        let default = sig.default_value();
        Ok(Prop {
            name: self.name()?.trim_start_matches('$').to_string(),
            visibility: self.visibility().into(),
            is_static: sig.has_word("static"),
            readonly: sig.has_word("readonly"),
            has_default: default.is_some(),
            default: default
                .as_deref()
                .map_or(Literal::Null, Literal::from_source),
            doc_comment: self.0.summary().doc_comment(),
            deprecated: self.is_deprecated(),
        })
    }

    /// The class constant, with its native type when the page shows one.
    pub(crate) fn constant(&self) -> Result<ClassConst> {
        let name = self.name()?;
        let sig = self.0.signature();
        let ty: Option<Ty> = sig.type_text().and_then(|t| t.ty());
        Ok(ClassConst {
            name,
            visibility: self.visibility().into(),
            is_final: sig.has_word("final"),
            ty,
            value: Literal::from_source(&sig.default_value().unwrap_or_default()),
            doc_comment: self.0.summary().doc_comment(),
            deprecated: self.is_deprecated(),
        })
    }
}
