//! Type expressions of the BetterReflection reader: parses one native or docblock type into a
//! `TypeRef`.

use crate::model::*;
use crate::php::json::ctx::*;
use crate::php::json::text::*;

impl Ctx {
    /// Parse a type string (native or docblock) into a [`TypeRef`].
    pub(crate) fn type_ref(
        &self,
        text: &str,
        fq: bool,
        ns: &str,
        nullable: Option<bool>,
    ) -> TypeRef {
        let text = norm_ws(text);
        let mut t = self.parse(&text, fq, ns);
        if nullable.is_some() {
            t.nullable = nullable;
        } else if t.nullable.is_none() {
            t.nullable = Some(
                t.text.starts_with('?')
                    || split_top(&t.text, '|')
                        .iter()
                        .any(|p| p.eq_ignore_ascii_case("null")),
            );
        }
        t
    }

    /// Parses one type expression into a [`TypeRef`], splitting unions, intersections, nullable and
    /// generic forms.
    pub(crate) fn parse(&self, text: &str, fq: bool, ns: &str) -> TypeRef {
        let text = text.trim();
        let unions = split_top(text, '|');
        if unions.len() > 1 {
            let mut t = TypeRef::text(text);
            t.args = unions.iter().map(|p| self.parse(p, fq, ns)).collect();
            return t;
        }
        let inters = split_top(text, '&');
        if inters.len() > 1 {
            let mut t = TypeRef::text(text);
            t.args = inters.iter().map(|p| self.parse(p, fq, ns)).collect();
            return t;
        }
        if let Some(rest) = text.strip_prefix('?') {
            let mut t = self.parse(rest, fq, ns);
            t.text = text.to_string();
            t.nullable = Some(true);
            return t;
        }
        if text.starts_with('(') && text.ends_with(')') {
            return self.parse(&text[1..text.len() - 1], fq, ns);
        }
        if let Some(inner) = text.strip_suffix("[]") {
            let mut t = TypeRef::text(text);
            t.origin = Origin::Builtin;
            t.args = vec![self.parse(inner, fq, ns)];
            return t;
        }
        let (base, args) = match text.find('<') {
            Some(i) if text.ends_with('>') => (&text[..i], Some(&text[i + 1..text.len() - 1])),
            _ => (text, None),
        };
        let (origin, target) = self.origin(base, fq, ns);
        let mut t = TypeRef::text(text);
        t.origin = origin;
        t.target = target;
        if let Some(a) = args {
            t.args = split_top(a, ',')
                .iter()
                .map(|p| self.parse(p, fq, ns))
                .collect();
        }
        t
    }
}
