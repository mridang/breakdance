//! Type expressions: one native or docblock type, parsed into a [`TypeRef`] with its nested types.

use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::depth_split::DepthSplit;
use crate::model::*;

/// One type expression to resolve, with the naming it is written in.
pub(crate) struct TypeExpr<'a> {
    ctx: &'a Ctx,
    fq: bool,
    ns: &'a str,
}

impl<'a> TypeExpr<'a> {
    pub(crate) fn new(ctx: &'a Ctx, fq: bool, ns: &'a str) -> Self {
        Self { ctx, fq, ns }
    }

    /// The type with its nullable flag: the given one, or one read from the text (a `?` prefix or a
    /// `null` member of a union).
    pub(crate) fn resolve(&self, text: &str, nullable: Option<bool>) -> TypeRef {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut t = self.parse(&text);
        if nullable.is_some() {
            t.nullable = nullable;
        } else if t.nullable.is_none() {
            t.nullable = Some(
                t.text.starts_with('?')
                    || DepthSplit::new(&t.text, '|')
                        .parts()
                        .iter()
                        .any(|p| p.eq_ignore_ascii_case("null")),
            );
        }
        t
    }

    /// Parses one type expression, splitting unions, intersections, nullable and generic forms.
    fn parse(&self, text: &str) -> TypeRef {
        let text = text.trim();
        let unions = DepthSplit::new(text, '|').parts();
        if unions.len() > 1 {
            let mut t = TypeRef::text(text);
            t.args = unions.iter().map(|p| self.parse(p)).collect();
            return t;
        }
        let inters = DepthSplit::new(text, '&').parts();
        if inters.len() > 1 {
            let mut t = TypeRef::text(text);
            t.args = inters.iter().map(|p| self.parse(p)).collect();
            return t;
        }
        if let Some(rest) = text.strip_prefix('?') {
            let mut t = self.parse(rest);
            t.text = text.to_string();
            t.nullable = Some(true);
            return t;
        }
        if text.starts_with('(') && text.ends_with(')') {
            return self.parse(&text[1..text.len() - 1]);
        }
        if let Some(inner) = text.strip_suffix("[]") {
            let mut t = TypeRef::text(text);
            t.origin = Origin::Builtin;
            t.args = vec![self.parse(inner)];
            return t;
        }
        let (base, args) = match text.find('<') {
            Some(i) if text.ends_with('>') => (&text[..i], Some(&text[i + 1..text.len() - 1])),
            _ => (text, None),
        };
        let (origin, target) = self.ctx.origin(base, self.fq, self.ns);
        let mut t = TypeRef::text(text);
        t.origin = origin;
        t.target = target;
        if let Some(a) = args {
            t.args = DepthSplit::new(a, ',')
                .parts()
                .iter()
                .map(|p| self.parse(p))
                .collect();
        }
        t
    }
}
