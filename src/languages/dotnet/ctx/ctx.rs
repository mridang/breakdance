//! The conversion context that resolves type names and their origins.

use crate::languages::dotnet::raw::consts::VALUE_TYPES;
use crate::languages::dotnet::text::split::split_args;
use crate::model::*;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Ctx<'a> {
    pub(crate) assembly: &'a str,
    pub(crate) known: BTreeSet<&'a str>,
    pub(crate) kinds: BTreeMap<&'a str, &'a str>,
}

impl Ctx<'_> {
    pub(crate) fn origin(&self, base: &str, scope: &[String]) -> (Origin, Option<String>) {
        if scope.iter().any(|g| g == base) {
            return (Origin::TypeParam, None);
        }
        let in_dump = self.known.contains(base);
        let target = in_dump.then(|| base.to_string());
        let origin = if in_dump || base.starts_with(&format!("{}.", self.assembly)) {
            Origin::Internal
        } else if base.starts_with("System.") || base.starts_with("Microsoft.") {
            Origin::Builtin
        } else if base.contains('.') {
            Origin::External
        } else {
            Origin::Unknown
        };
        (origin, target)
    }

    pub(crate) fn parse(&self, text: &str, scope: &[String]) -> TypeRef {
        let text = text.trim();
        if let Some(inner) = text.strip_suffix('?') {
            let i = self.parse(inner, scope);
            return TypeRef {
                text: text.to_string(),
                nullable: Some(true),
                ..i
            };
        }
        if let Some(inner) = text.strip_suffix('*') {
            let mut t = TypeRef::text(text);
            t.origin = Origin::Builtin;
            t.args = vec![self.parse(inner, scope)];
            return t;
        }
        if text.ends_with(']')
            && let Some(open) = text.rfind('[')
            && text[open + 1..text.len() - 1].chars().all(|c| c == ',')
        {
            let mut t = TypeRef::text(text);
            t.origin = Origin::Builtin;
            t.args = vec![self.parse(&text[..open], scope)];
            return t;
        }
        let mut t = TypeRef::text(text);
        let mut base = text.to_string();
        if text.ends_with('>')
            && let Some(lt) = text.find('<')
        {
            let args = split_args(&text[lt + 1..text.len() - 1]);
            base = format!("{}`{}", &text[..lt], args.len());
            t.args = args.iter().map(|a| self.parse(a, scope)).collect();
        }
        let (o, target) = self.origin(&base, scope);
        t.origin = o;
        t.target = target;
        t
    }

    pub(crate) fn is_value_type(&self, t: &TypeRef) -> bool {
        let base = t.text.split(['<', '?', '[', '*']).next().unwrap_or("");
        VALUE_TYPES.contains(&base)
            || t.target
                .as_deref()
                .and_then(|x| self.kinds.get(x))
                .is_some_and(|k| *k == "struct" || *k == "enum")
    }
}
