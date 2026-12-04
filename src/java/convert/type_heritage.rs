//! The supertypes of a type symbol, and the metadata a class record carries beside them.

use super::context::Ctx;
use super::deprecation::deprecation;
use super::modifiers::is_internal;
use super::type_ref::parse_type;
use crate::java::dump::JType;
use crate::model::{Kind, Origin, Supertype, Symbol, Unresolved};
use serde_json::json;

/// Adds the supertypes of a type: its superclass, unless implicit, then its interfaces. A type with
/// an external supertype is recorded as unresolved, since the dump does not list the inherited
/// members.
pub(crate) fn supertypes(
    t: &JType,
    kind: Kind,
    cx: &Ctx,
    s: &mut Symbol,
    unresolved: &mut Vec<Unresolved>,
) {
    let rel = if kind == Kind::Interface {
        "extends"
    } else {
        "implements"
    };
    let implicit = |sc: &str| {
        sc == "java.lang.Object" || sc == "java.lang.Record" || sc.starts_with("java.lang.Enum<")
    };
    if let Some(sc) = t.superclass.as_deref().filter(|sc| !implicit(sc)) {
        s.supertypes.push(Supertype {
            relation: "extends".into(),
            ty: parse_type(sc, cx, false),
        });
    }
    for i in &t.interfaces {
        s.supertypes.push(Supertype {
            relation: rel.into(),
            ty: parse_type(i, cx, false),
        });
    }
    for st in &s.supertypes {
        if st.ty.origin == Origin::External {
            unresolved.push(Unresolved {
                symbol: Some(s.id.clone()),
                reason: format!(
                    "inherited members from external supertype {} are not listed",
                    st.ty.text
                ),
            });
        }
    }
}

/// Copies the record's deprecation, internal mark, docs, annotations and the `ext` keys that
/// say how the javadoc declared the type.
pub(crate) fn type_metadata(t: &JType, s: &mut Symbol) {
    s.deprecated = deprecation(t.deprecated, &t.annotations, &t.doc);
    s.internal = is_internal(&t.annotations, &t.doc);
    s.docs = t.doc.clone();
    s.annotations = t.annotations.clone();
    s.ext
        .insert("java_kind".into(), json!(t.kind.to_lowercase()));
    s.ext.insert("kind".into(), json!(t.kind));
    s.ext.insert("nesting".into(), json!(t.nesting));
    s.ext.insert("modifiers".into(), json!(t.modifiers));
    if let Some(sc) = &t.superclass {
        s.ext.insert("superclass".into(), json!(sc));
    }
    if !t.permits.is_empty() {
        s.ext.insert("permits".into(), json!(t.permits));
    }
}
