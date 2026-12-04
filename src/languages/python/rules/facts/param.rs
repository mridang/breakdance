//! The details the Python parameter rules report on the parameter lists of an old and a new
//! function.

use crate::ir::rules::core::param::Param;

/// The parameter lists of a function pair. Each method returns one detail per parameter the rule
/// reports: a name, or `name: old -> new`. A parameter's kind is Griffe's name for it:
/// `positional_only`, `positional`, `keyword_only`, `variadic` (`*args`) or `keyword_variadic`
/// (`**kwargs`).
pub(crate) struct ParamChange<'a> {
    old: &'a [Param],
    new: &'a [Param],
    args: bool,
    kwargs: bool,
}

impl<'a> ParamChange<'a> {
    /// The parameter lists of the old and the new function, in position order.
    pub(crate) fn new(old: &'a [Param], new: &'a [Param]) -> Self {
        Self {
            old,
            new,
            args: new.iter().any(|p| Self::kind(p) == "variadic"),
            kwargs: new.iter().any(|p| Self::kind(p) == "keyword_variadic"),
        }
    }

    /// Old parameters that are gone and that no `*args` or `**kwargs` of the new one absorbs.
    pub(crate) fn removed(&self) -> Vec<String> {
        let absorbed = |o: &Param| match Self::kind(o) {
            "keyword_only" => self.kwargs,
            "positional_only" => self.args,
            "positional" => self.args && self.kwargs,
            _ => false,
        };
        self.old
            .iter()
            .filter(|o| Self::named(self.new, o.name()).next().is_none() && !absorbed(o))
            .map(|o| o.name().to_string())
            .collect()
    }

    /// Positional parameters whose index changed.
    pub(crate) fn moved(&self) -> Vec<String> {
        let positional = |p: &Param| matches!(Self::kind(p), "positional" | "positional_only");
        self.details(|o, n| {
            let (from, to) = (o.position(), n.position());
            (positional(o) && positional(n) && from != to)
                .then(|| format!("{}: position {from} -> {to}", o.name()))
        })
    }

    /// Parameters whose kind changed in one of Griffe's incompatible directions.
    pub(crate) fn kind_changed(&self) -> Vec<String> {
        self.details(|o, n| {
            let (from, to) = (Self::kind(o), Self::kind(n));
            let incompatible =
                matches!(
                    (from, to),
                    ("positional_only", "keyword_only")
                        | ("keyword_only", "positional_only")
                        | ("positional", "positional_only" | "keyword_only")
                ) || (to == "keyword_variadic" && from != "keyword_only" && !self.args)
                    || (to == "variadic" && from != "positional_only" && !self.kwargs);
            (from != to && incompatible).then(|| format!("{}: {from} -> {to}", o.name()))
        })
    }

    /// Optional in the old function, required in the new one.
    pub(crate) fn became_required(&self) -> Vec<String> {
        self.old
            .iter()
            .filter(|o| {
                o.is_optional() && Self::named(self.new, o.name()).any(|n| !n.is_optional())
            })
            .map(|o| o.name().to_string())
            .collect()
    }

    /// Optional in both, neither variadic, with a different default text.
    pub(crate) fn default_changed(&self) -> Vec<String> {
        let plain = |p: &Param| {
            p.is_optional() && !matches!(Self::kind(p), "variadic" | "keyword_variadic")
        };
        self.details(|o, n| {
            let (before, after) = (o.default_text(), n.default_text());
            (plain(o) && plain(n) && before != after).then(|| {
                let (before, after) = (before.unwrap_or(""), after.unwrap_or(""));
                format!("{}: {before} -> {after}", o.name())
            })
        })
    }

    /// Annotated in both with different annotation text. Widening to `| None` or
    /// `Optional[...]` keeps every value the old annotation accepted, so it is not reported.
    pub(crate) fn type_changed(&self) -> Vec<String> {
        self.details(|o, n| {
            let (from, to) = (o.type_text()?, n.type_text()?);
            let widened = to == format!("{from} | None") || to == format!("Optional[{from}]");
            (from != to && !widened).then(|| format!("{}: {from} -> {to}", o.name()))
        })
    }

    /// Required new parameters whose name did not exist before.
    pub(crate) fn added_required(&self) -> Vec<String> {
        self.new
            .iter()
            .filter(|n| !n.is_optional() && Self::named(self.old, n.name()).next().is_none())
            .map(|n| n.name().to_string())
            .collect()
    }

    /// The details `grade` reports on each old parameter and every new parameter of its name.
    fn details(&self, grade: impl Fn(&Param, &Param) -> Option<String>) -> Vec<String> {
        self.old
            .iter()
            .flat_map(|o| Self::named(self.new, o.name()).filter_map(|n| grade(o, n)))
            .collect()
    }

    /// The parameters of a list with this name. A name names at most one parameter in valid
    /// Python.
    fn named<'p>(params: &'p [Param], name: &'p str) -> impl Iterator<Item = &'p Param> {
        params.iter().filter(move |p| p.name() == name)
    }

    /// Griffe's name for the parameter's kind, empty when the kind is not one of Python's.
    fn kind(param: &Param) -> &str {
        match param.kind() {
            kind @ ("positional_only" | "positional" | "keyword_only" | "variadic"
            | "keyword_variadic") => kind,
            _ => "",
        }
    }
}
