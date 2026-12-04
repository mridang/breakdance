//! The parameter list of a callable as its texts, lowered into model parameters.

use super::scope::Scope;
use super::self_param::{Receiver, SelfParam};
use super::text::Text;
use crate::model::{Param, ParamKind};

/// The parameters of a callable, each as written between its commas.
pub(crate) struct ParamList(pub(crate) Vec<String>);

impl ParamList {
    /// The receiver, if the list starts with one, and the other parameters in order.
    pub(crate) fn lower(&self, sc: &Scope<'_>) -> (Option<SelfParam>, Vec<Param>) {
        let mut receiver = None;
        let mut params = vec![];
        for p in &self.0 {
            if let Some(kind) = Receiver::of(p) {
                receiver = Some(SelfParam {
                    kind,
                    text: p.clone(),
                });
            } else if p == "..." {
                params.push(Param {
                    name: "...".into(),
                    kind: ParamKind::Variadic,
                    ty: None,
                    optional: false,
                    default: None,
                });
            } else {
                let (name, ty) = Text(p)
                    .split_colon()
                    .unwrap_or_else(|| (p.clone(), String::new()));
                params.push(Param {
                    name: name.trim_start_matches("mut ").to_string(),
                    kind: ParamKind::Positional,
                    ty: (!ty.is_empty()).then(|| sc.type_ref(&ty)),
                    optional: false,
                    default: None,
                });
            }
        }
        (receiver, params)
    }
}
