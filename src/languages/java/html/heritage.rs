//! The supertypes of a type, read from its `extends`, `implements` and `permits` text.

use super::type_text::TypeText;
use crate::languages::java::dump::TypeKind;

/// The supertypes a type page prints. Implicit ones (`Object`, `Enum`, `Record`, `Annotation`)
/// are filled in as the dump spells them.
pub(crate) struct Heritage {
    pub(crate) superclass: Option<String>,
    pub(crate) interfaces: Vec<String>,
    pub(crate) permits: Vec<String>,
}

impl Heritage {
    /// Reads the supertypes of a type of `kind` named `qn` from its heritage text.
    pub(crate) fn read(text: &str, kind: TypeKind, qn: &str) -> Self {
        let (rest, permits) = match text.split_once(" permits ") {
            Some((a, b)) => (a, TypeText::split_outside(b, ',')),
            None => (text, Vec::new()),
        };
        let body = rest.trim();
        let (ext, imp) = match body.strip_prefix("extends ") {
            Some(b) => match b.split_once(" implements ") {
                Some((e, i)) => (e, i),
                None => (b, ""),
            },
            None => ("", body.strip_prefix("implements ").unwrap_or("")),
        };
        let ext: Vec<String> = TypeText::split_outside(ext, ',')
            .iter()
            .map(|t| TypeText::normalize(t))
            .collect();
        let imp: Vec<String> = TypeText::split_outside(imp, ',')
            .iter()
            .map(|t| TypeText::normalize(t))
            .collect();
        let permits = permits.iter().map(|t| TypeText::normalize(t)).collect();
        match kind {
            TypeKind::Interface => Self {
                superclass: None,
                interfaces: ext,
                permits,
            },
            TypeKind::AnnotationType => Self {
                superclass: None,
                interfaces: vec!["java.lang.annotation.Annotation".into()],
                permits,
            },
            TypeKind::Enum => Self {
                superclass: Some(format!("java.lang.Enum<{qn}>")),
                interfaces: imp,
                permits,
            },
            TypeKind::Record => Self {
                superclass: Some("java.lang.Record".into()),
                interfaces: imp,
                permits,
            },
            TypeKind::Class => Self {
                superclass: Some(
                    ext.first()
                        .cloned()
                        .unwrap_or_else(|| "java.lang.Object".into()),
                ),
                interfaces: imp,
                permits,
            },
        }
    }
}
