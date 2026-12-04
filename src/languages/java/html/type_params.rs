//! Type parameters read from javadoc text: a declared name's `<T extends A & B, U>` list.

use super::type_text::TypeText;
use crate::languages::java::dump::JTypeParam;

/// The type parameters a declaration names.
pub(crate) struct TypeParams(Vec<JTypeParam>);

impl TypeParams {
    /// The type parameters inside the first `<...>` of a name such as `Shapes<T extends X>`.
    pub(crate) fn of_name(name: &str) -> Self {
        match (name.find('<'), name.rfind('>')) {
            (Some(a), Some(b)) if b > a => Self::parse(&name[a + 1..b]),
            _ => Self(Vec::new()),
        }
    }

    /// The type parameters of the text inside the angle brackets: `T extends A & B, U`.
    pub(crate) fn parse(inner: &str) -> Self {
        Self(
            TypeText::split_outside(inner, ',')
                .into_iter()
                .map(|p| {
                    let (name, bounds) = match p.split_once(" extends ") {
                        Some((n, b)) => (n.trim().to_string(), TypeText::split_outside(b, '&')),
                        None => (p.clone(), Vec::new()),
                    };
                    JTypeParam {
                        name,
                        bounds: bounds.iter().map(|b| TypeText::normalize(b)).collect(),
                    }
                })
                .collect(),
        )
    }

    /// The type parameters, as the records carry them.
    pub(crate) fn into_vec(self) -> Vec<JTypeParam> {
        self.0
    }
}
