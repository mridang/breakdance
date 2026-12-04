//! The parameters of one function, read from the IR with the kinds, defaults and annotations the
//! rules compare.

use crate::ir::schema::{params_of, type_row};
use crate::ir::vocab::ParamKind;
use anyhow::Result;
use rusqlite::Connection;

/// One parameter of a callable.
pub struct Param {
    /// The parameter's name.
    pub name: String,
    /// The parameter's index in the signature.
    pub position: i64,
    kind: Option<ParamKind>,
    /// Whether the parameter has a default, so callers may omit it.
    pub optional: bool,
    /// The default's source text, if it has one.
    pub default: Option<String>,
    /// The annotation text, `None` when the parameter has none.
    pub ty: Option<String>,
}

impl Param {
    /// Whether the parameter is positional-only, before the `/` marker.
    pub fn is_positional_only(&self) -> bool {
        self.kind == Some(ParamKind::PositionalOnly)
    }

    /// Whether the parameter takes a position or a keyword, the ordinary parameter.
    pub fn is_positional(&self) -> bool {
        self.kind == Some(ParamKind::PositionalOrKeyword)
    }

    /// Whether the parameter takes a position, whether or not it also takes a keyword.
    pub fn is_positional_arg(&self) -> bool {
        self.is_positional() || self.is_positional_only()
    }

    /// Whether the parameter is keyword-only, after the `*` marker.
    pub fn is_keyword_only(&self) -> bool {
        self.kind == Some(ParamKind::KeywordOnly)
    }

    /// Whether the parameter is `*args`.
    pub fn is_variadic(&self) -> bool {
        self.kind == Some(ParamKind::VarPositional)
    }

    /// Whether the parameter is `**kwargs`.
    pub fn is_keyword_variadic(&self) -> bool {
        self.kind == Some(ParamKind::VarKeyword)
    }

    /// Whether the parameter is `*args` or `**kwargs`.
    pub fn is_any_variadic(&self) -> bool {
        self.is_variadic() || self.is_keyword_variadic()
    }

    /// Griffe's name for the parameter's kind, empty when the kind is unknown.
    pub fn kind_name(&self) -> &'static str {
        match self.kind {
            Some(ParamKind::PositionalOnly) => "positional_only",
            Some(ParamKind::PositionalOrKeyword) => "positional",
            Some(ParamKind::KeywordOnly) => "keyword_only",
            Some(ParamKind::VarPositional) => "variadic",
            Some(ParamKind::VarKeyword) => "keyword_variadic",
            None => "",
        }
    }

    /// Whether the change of this parameter's kind to `to` is one of Griffe's incompatible
    /// directions. `args` and `kwargs` tell whether the new signature swallows extra arguments.
    pub fn is_incompatible_kind_change(&self, to: &Param, args: bool, kwargs: bool) -> bool {
        (self.is_positional_only() && to.is_keyword_only())
            || (self.is_keyword_only() && to.is_positional_only())
            || (self.is_positional() && (to.is_positional_only() || to.is_keyword_only()))
            || (to.is_keyword_variadic() && !self.is_keyword_only() && !args)
            || (to.is_variadic() && !self.is_positional_only() && !kwargs)
    }

    /// The annotation change from this parameter to `to`, when both annotate and the new text
    /// is not a widening. Widening to `| None` or `Optional[...]` keeps every value the old
    /// annotation accepted.
    pub fn annotation_change(&self, to: &Param) -> Option<String> {
        let (Some(from), Some(target)) = (self.ty.as_deref(), to.ty.as_deref()) else {
            return None;
        };
        if from == target
            || target == format!("{from} | None")
            || target == format!("Optional[{from}]")
        {
            return None;
        }
        Some(format!("{}: {from} -> {target}", self.name))
    }
}

/// The parameter list of one function, in position order.
pub struct Parameters(Vec<Param>);

impl Parameters {
    /// Reads the parameter list of a symbol.
    pub fn load(conn: &Connection, symbol_id: i64) -> Result<Self> {
        params_of(conn, symbol_id)?
            .into_iter()
            .map(|p| -> Result<Param> {
                let ty = match p.type_id {
                    Some(id) => Some(type_row(conn, id)?.text),
                    None => None,
                };
                Ok(Param {
                    name: p.name,
                    position: p.position,
                    kind: p.param_kind,
                    optional: p.optional,
                    default: p.default_text,
                    ty,
                })
            })
            .collect::<Result<Vec<_>>>()
            .map(Parameters)
    }

    /// Every parameter, in position order.
    pub fn all(&self) -> &[Param] {
        &self.0
    }

    /// The parameters with this name. A name names at most one parameter in valid Python.
    pub fn named(&self, name: &str) -> impl Iterator<Item = &Param> {
        self.0.iter().filter(move |p| p.name == name)
    }

    /// Whether the signature has a `*args` parameter.
    pub fn has_variadic(&self) -> bool {
        self.0.iter().any(Param::is_variadic)
    }

    /// Whether the signature has a `**kwargs` parameter.
    pub fn has_keyword_variadic(&self) -> bool {
        self.0.iter().any(Param::is_keyword_variadic)
    }

    /// Whether this signature's variadic parameters absorb the old parameter `old`, so that
    /// removing it breaks no call.
    pub fn absorbs(&self, old: &Param) -> bool {
        if old.is_keyword_only() {
            self.has_keyword_variadic()
        } else if old.is_positional_only() {
            self.has_variadic()
        } else if old.is_positional() {
            self.has_variadic() && self.has_keyword_variadic()
        } else {
            false
        }
    }
}
