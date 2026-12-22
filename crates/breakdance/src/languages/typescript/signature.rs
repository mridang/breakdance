//! Signature text as TypeDoc prints it: the name's optionality, the type parameters, the
//! parameters, the type and the value. Brackets are scanned with the core `Brackets`, which never
//! counts a bracket inside a string literal and does not close a bracket at `=>`.

use crate::base::html::{Brackets, collapse_whitespace, parameter_parts};
use crate::model::{Param, ParamKind, TypeParam, TypeRef};

/// One signature's parsed text: optionality, type parameters, parameters, type and value.
#[derive(Default, Clone)]
pub(crate) struct SigText {
    /// Whether the name is marked `?`.
    pub(crate) optional: bool,
    /// The type parameter list as printed, `<T extends X>`.
    pub(crate) tparams: Option<String>,
    /// The parameters, with their types as written: none for a property, variable or alias.
    pub(crate) params: Option<Vec<Param>>,
    /// The type of a property, variable or alias, or the return type of a callable.
    pub(crate) ty: Option<String>,
    /// The value printed after ` = `.
    pub(crate) value: Option<String>,
    /// The text inside `[...]` of an index signature.
    pub(crate) index_key: Option<String>,
}

impl SigText {
    /// Round, square, curly and angle brackets, with `=>` closing nothing.
    const BRACKETS: Brackets = Brackets::with_angles(&["->", "=>"]);

    /// Parses one signature as TypeDoc prints it: `name?<T>(a: X, b?: Y): Z`, `name: T = v`,
    /// `[key: K]: V`, `get name(): T`, `new Name<T>(...): Name<T>`. A callable's type follows
    /// its parameter list and it has no value.
    pub(crate) fn parse(text: &str) -> Self {
        let t = text.trim();
        if t.starts_with('[') {
            return Self::index(t);
        }
        if let Some(alias) = t.strip_prefix("type ") {
            return Self::alias(alias);
        }
        let unkeyed = ["get ", "set ", "new "].map(|kw| t.strip_prefix(kw));
        let t = unkeyed.into_iter().flatten().next().unwrap_or(t);
        let end = t.find(['<', '(', ':', '?', '=', ' ']).unwrap_or(t.len());
        let (optional, rest) = Self::marked(&t[end..], "?");
        let (tparams, rest) = match Self::closing(rest, '<') {
            Some(c) => (Some(rest[..=c].to_string()), &rest[c + 1..]),
            None => (None, rest),
        };
        let (params, rest) = match Self::closing(rest, '(') {
            Some(c) => (Some(Self::params(&rest[1..c])), rest[c + 1..].trim_start()),
            None => (None, rest),
        };
        let typed = rest.strip_prefix(':').map(str::trim_start);
        let valued = typed.filter(|_| params.is_none());
        let at = valued.and_then(|r| Self::BRACKETS.find_top(r, " = "));
        let (ty, value) = match (typed, at) {
            (Some(r), Some(i)) => (Some(&r[..i]), Some(collapse_whitespace(&r[i + 3..]))),
            (typed, _) => (typed, None),
        };
        Self {
            optional,
            tparams,
            params,
            ty: ty.map(collapse_whitespace),
            value,
            index_key: None,
        }
    }

    /// A type alias declaration as TypeDoc prints one whose type is an object literal,
    /// `Name<T> = { ... }`: its type parameters, and the aliased type as the type.
    fn alias(text: &str) -> Self {
        let end = text.find(['<', '=', ' ']).unwrap_or(text.len());
        let rest = text[end..].trim_start();
        let (tparams, rest) = match Self::closing(rest, '<') {
            Some(c) => (Some(rest[..=c].to_string()), rest[c + 1..].trim_start()),
            None => (None, rest),
        };
        Self {
            tparams,
            ty: rest.strip_prefix('=').map(collapse_whitespace),
            ..Self::default()
        }
    }

    /// Whether the text starts with `mark`, and the text after it.
    fn marked<'t>(text: &'t str, mark: &str) -> (bool, &'t str) {
        text.strip_prefix(mark)
            .map_or((false, text), |rest| (true, rest))
    }

    /// The index of the bracket that closes the one `text` opens with `open`, if it does.
    fn closing(text: &str, open: char) -> Option<usize> {
        let opens = text.starts_with(open);
        opens
            .then(|| Self::BRACKETS.matching_close(text, 0))
            .flatten()
    }

    /// An index signature `[key: K]: V`: its key and value type, or nothing when the key bracket
    /// never closes.
    fn index(t: &str) -> Self {
        let close = Self::closing(t, '[');
        let index = close.map(|c| Self {
            index_key: Some(t[1..c].trim().to_string()),
            ty: t[c + 1..]
                .trim_start()
                .strip_prefix(':')
                .map(collapse_whitespace),
            ..Self::default()
        });
        index.unwrap_or_default()
    }

    /// The parameters between a signature's parentheses: `name?: T` and `...rest: T[]`, each
    /// with its type as written. Empty parts are dropped.
    fn params(text: &str) -> Vec<Param> {
        let parts = parameter_parts(text);
        let params = parts.iter().map(|part| {
            let (rest, p) = Self::marked(part, "...");
            let end = p.find([':', '?']).unwrap_or(p.len());
            let (optional, after) = Self::marked(&p[end..], "?");
            let ty = after.strip_prefix(':').map(collapse_whitespace);
            let kinds = [ParamKind::Positional, ParamKind::Variadic];
            Param {
                name: p[..end].trim().to_string(),
                kind: kinds[usize::from(rest)],
                ty: ty.map(TypeRef::text),
                optional,
                default: None,
            }
        });
        params.collect()
    }

    /// The parameters as a callable's id spells them: each type without spaces, `any` when it
    /// has none, after `...` for a rest parameter, joined by commas.
    pub(crate) fn key(&self) -> String {
        let params = self.params.iter().flatten().map(|p| {
            let ty =
                p.ty.as_ref()
                    .map_or("any".into(), |t| t.text.replace(' ', ""));
            let rest = if p.kind == ParamKind::Variadic {
                "..."
            } else {
                ""
            };
            format!("{rest}{ty}")
        });
        params.collect::<Vec<_>>().join(",")
    }

    /// The type parameter list a declaration prints right after its name, such as `<T extends X>`
    /// in `interface Box<T extends X> {`, or none when the text has no list after `name`. A list
    /// after another name, such as the superclass's `Base<T>` in `class A extends Base<T>`, is not
    /// the declaration's list.
    pub(crate) fn declared_list(text: &str, name: &str) -> Option<String> {
        let open = text.find('<')?;
        let head = text[..open].trim_end();
        let before = head.strip_suffix(name)?;
        let named = before.is_empty() || before.ends_with(char::is_whitespace);
        let close = Self::closing(&text[open..], '<')?;
        named.then(|| text[open..=open + close].to_string())
    }

    /// The type parameters the signature prints, `<T extends X = Y, U>`, with their bounds and
    /// defaults. Text that is not a list gives none.
    pub(crate) fn type_params(&self) -> Vec<TypeParam> {
        let list = self.tparams.as_deref().map(str::trim);
        let inner = list.and_then(|t| t.strip_prefix('<')?.strip_suffix('>'));
        let parts = parameter_parts(inner.unwrap_or(""));
        parts.iter().filter_map(|p| Self::type_param(p)).collect()
    }

    /// One type parameter such as `in T extends X = Y`, with its bound and default.
    fn type_param(item: &str) -> Option<TypeParam> {
        let item = item.trim();
        let unmarked = ["in ", "out ", "const "].map(|m| item.strip_prefix(m));
        let item = unmarked.into_iter().flatten().next().unwrap_or(item).trim();
        let named = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
        let end = item.find(|c: char| !named(c)).unwrap_or(item.len());
        let rest = item[end..].trim();
        let (bound, rest) = match rest.strip_prefix("extends ") {
            Some(r) => {
                let cut = Self::BRACKETS.find_top(r, " = ").unwrap_or(r.len());
                (Some(collapse_whitespace(&r[..cut])), r[cut..].trim())
            }
            None => (None, rest),
        };
        let default = rest.strip_prefix('=').map(collapse_whitespace);
        (end > 0).then(|| TypeParam {
            name: item[..end].to_string(),
            bounds: bound.map(TypeRef::text).into_iter().collect(),
            variance: None,
            default: default.map(TypeRef::text),
        })
    }
}

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
