//! Builds the signature of a callable: each parameter with its kind, annotation and default, and
//! its return type.

use super::Ctx;
use crate::languages::python::html::{ArgKind, Parameter};
use crate::model::{Param, ParamKind, Signature, TypeRef};

impl From<ArgKind> for ParamKind {
    fn from(kind: ArgKind) -> Self {
        match kind {
            ArgKind::PositionalOrKeyword => ParamKind::Positional,
            ArgKind::PositionalOnly => ParamKind::PositionalOnly,
            ArgKind::KeywordOnly => ParamKind::KeywordOnly,
            ArgKind::VariadicPositional => ParamKind::Variadic,
            ArgKind::VariadicKeyword => ParamKind::KeywordVariadic,
        }
    }
}

impl Ctx<'_> {
    /// The signature of a callable. The first parameter is dropped when it is the receiver of an
    /// instance method.
    pub(super) fn signature(
        &self,
        scope: &str,
        parameters: &[Parameter],
        drop_first: bool,
        returns: Option<TypeRef>,
    ) -> Signature {
        let params = parameters
            .iter()
            .skip(usize::from(drop_first))
            .map(|p| {
                let kind: ParamKind = p.kind.into();
                let default = p.default.clone();
                let optional = default.is_some()
                    || matches!(kind, ParamKind::Variadic | ParamKind::KeywordVariadic);
                Param {
                    name: p.name.clone(),
                    kind,
                    ty: self.opt_type_ref(scope, p.annotation.as_deref()),
                    optional,
                    default,
                }
            })
            .collect();
        Signature {
            params,
            returns,
            throws: vec![],
        }
    }
}
