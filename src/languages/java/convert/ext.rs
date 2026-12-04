//! The `ext` entries the Java adapter writes on a symbol. Every key is set here, from typed values,
//! so this is the one place the adapter builds JSON.

use crate::languages::java::dump::{JMember, JParam, JType, MemberKind, Modifier};
use crate::model::Symbol;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The `ext` entries one symbol gets from the javadoc it was read from.
#[derive(Default)]
pub(crate) struct Ext(BTreeMap<String, Value>);

impl Ext {
    /// The keys a type carries: how javadoc declared it, its modifiers and its non-implicit
    /// supertypes.
    pub(crate) fn of_type(t: &JType) -> Self {
        let mut ext = Self::default();
        ext.put("java_kind", json!(t.kind.name().to_lowercase()));
        ext.put("kind", json!(t.kind.name()));
        ext.put("nesting", json!(t.nesting.name()));
        ext.put("modifiers", json!(words(&t.modifiers)));
        if let Some(sc) = &t.superclass {
            ext.put("superclass", json!(sc));
        }
        if !t.permits.is_empty() {
            ext.put("permits", json!(t.permits));
        }
        ext
    }

    /// The keys a method, constructor, field or record component carries.
    pub(crate) fn of_member(m: &JMember) -> Self {
        let mut ext = Self::default();
        ext.put("kind", json!(m.kind.name()));
        ext.put("modifiers", json!(words(&m.modifiers)));
        if let Some(r) = &m.return_type {
            ext.put("returnType", json!(r));
        }
        if m.var_args {
            ext.put("varArgs", json!(true));
        }
        ext
    }

    /// The keys a field carries: whether it is a record component, and an enum constant's position.
    pub(crate) fn of_field(kind: MemberKind, ordinal: Option<usize>) -> Self {
        let mut ext = Self::default();
        if kind == MemberKind::RecordComponent {
            ext.put("record_component", json!(true));
        }
        if let Some(o) = ordinal {
            ext.put("ordinal", json!(o));
        }
        ext
    }

    /// The annotations of the parameters that have any, keyed by parameter name.
    pub(crate) fn of_params(params: &[JParam]) -> Self {
        let mut ext = Self::default();
        let mut annotated = serde_json::Map::new();
        for p in params.iter().filter(|p| !p.annotations.is_empty()) {
            annotated.insert(p.name.clone(), json!(p.annotations));
        }
        if !annotated.is_empty() {
            ext.put("param_annotations", Value::Object(annotated));
        }
        ext
    }

    /// What the HTML input cannot give for a symbol.
    pub(crate) fn html_omits(omits: &[&str]) -> Self {
        let mut ext = Self::default();
        ext.put("html_omits", json!(omits));
        ext
    }

    /// Adds the entries to the symbol.
    pub(crate) fn apply(self, s: &mut Symbol) {
        s.ext.extend(self.0);
    }

    fn put(&mut self, key: &str, value: Value) {
        self.0.insert(key.to_string(), value);
    }
}

/// The modifier words, in the order they are held.
fn words(modifiers: &[Modifier]) -> Vec<&str> {
    modifiers.iter().map(Modifier::word).collect()
}
