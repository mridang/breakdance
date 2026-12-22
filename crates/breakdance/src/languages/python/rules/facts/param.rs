//! The details the Python parameter rules report on the parameter lists of an old and a new
//! function.

use super::annotation::Annotation;
use super::lineage::Lineage;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;

/// One detail a parameter rule reports: the text its message shows, the parameter it is about and
/// the old and new values of the change, when the change has them.
pub(crate) struct ParamDetail {
    /// The text the finding's message shows for the detail.
    pub(crate) detail: String,
    /// The parameter the detail is about.
    pub(crate) parameter: String,
    /// The old and the new value, for a change that has them.
    pub(crate) change: Option<(String, String)>,
}

impl ParamDetail {
    /// A detail about the parameter `name` alone.
    fn named(name: &str) -> Self {
        Self {
            detail: name.to_string(),
            parameter: name.to_string(),
            change: None,
        }
    }

    /// The hit at `symbol` that reports this detail under `code`.
    pub(crate) fn hit(self, symbol: &Symbol, code: Code) -> Hit {
        let hit = Hit::about(symbol, self.detail)
            .code(code)
            .parameter(self.parameter);
        match self.change {
            Some((before, after)) => hit.change(before, after),
            None => hit,
        }
    }
}

/// The parameter lists of a function pair. Each method returns one detail per parameter the rule
/// reports: a name, or `name: old -> new`. A parameter's kind is Griffe's name for it:
/// `positional_only`, `positional`, `keyword_only`, `variadic` (`*args`) or `keyword_variadic`
/// (`**kwargs`).
pub(crate) struct ParamChange<'a> {
    old: &'a [Param],
    new: &'a [Param],
    args: bool,
    kwargs: bool,
    lineage: Option<Lineage<'a>>,
}

impl<'a> ParamChange<'a> {
    /// The parameter lists of the old and the new function, in position order.
    pub(crate) fn new(old: &'a [Param], new: &'a [Param]) -> Self {
        Self {
            old,
            new,
            args: new.iter().any(|p| Self::kind(p) == "variadic"),
            kwargs: new.iter().any(|p| Self::kind(p) == "keyword_variadic"),
            lineage: None,
        }
    }

    /// These lists read with the classes of the change, so a parameter that widens to a class its
    /// old annotation inherits from is not reported as a type change.
    pub(crate) fn with_lineage(self, lineage: Lineage<'a>) -> Self {
        Self {
            lineage: Some(lineage),
            ..self
        }
    }

    /// Old parameters that are gone and that no `*args` or `**kwargs` of the new one absorbs. An
    /// unknown kind may be positional-only, which `*args` absorbs, so it is absorbed by `*args`. A
    /// positional-only parameter that the new function replaces with a positional-only parameter at
    /// the same position is renamed, and no caller can have named it.
    pub(crate) fn removed(&self) -> Vec<ParamDetail> {
        let absorbed = |o: &Param| match Self::kind(o) {
            "keyword_only" => self.kwargs,
            "positional_only" | "unknown" => self.args,
            "positional" => self.args && self.kwargs,
            _ => false,
        };
        self.old
            .iter()
            .filter(|o| Self::named(self.new, o.name()).next().is_none() && !absorbed(o))
            .filter(|o| !Self::renamed_in_place(o, self.new))
            .map(|o| ParamDetail::named(o.name()))
            .collect()
    }

    /// Positional parameters whose index changed. An unknown kind is positional or
    /// positional-only, so it counts as positional.
    pub(crate) fn moved(&self) -> Vec<ParamDetail> {
        let positional =
            |p: &Param| matches!(Self::kind(p), "positional" | "positional_only" | "unknown");
        self.details(|o, n| {
            let (from, to) = (o.position(), n.position());
            (positional(o) && positional(n) && from != to).then(|| ParamDetail {
                detail: format!("{}: position {from} -> {to}", o.name()),
                parameter: o.name().to_string(),
                change: Some((from.to_string(), to.to_string())),
            })
        })
    }

    /// Parameters whose kind changed in one of Griffe's incompatible directions. A new parameter
    /// of an unknown kind is never compared, since it may be either of two kinds. An old one of an
    /// unknown kind is compared only in the directions that break whichever kind it has.
    pub(crate) fn kind_changed(&self) -> Vec<ParamDetail> {
        self.details(|o, n| {
            let (from, to) = (Self::kind(o), Self::kind(n));
            self.kind_breaks(o, n).then(|| ParamDetail {
                detail: format!("{}: {from} -> {to}", o.name()),
                parameter: o.name().to_string(),
                change: Some((from.to_string(), to.to_string())),
            })
        })
    }

    /// Whether the kind of the old parameter `o` changing to the kind of the new one `n` is one of
    /// Griffe's incompatible directions. A kind that did not change is never incompatible.
    fn kind_breaks(&self, o: &Param, n: &Param) -> bool {
        let (from, to) = (Self::kind(o), Self::kind(n));
        from != to
            && match (from, to) {
                (_, "unknown") => false,
                ("unknown", _) => self.breaks_unknown(to),
                _ => self.breaks(from, to),
            }
    }

    /// Whether the way the old parameter at position `at` is passed changes in a way that leaves
    /// calls working, judged by name as the named rules judge it. Its kind must not change in an
    /// incompatible direction, and an optional parameter must not become required. An old
    /// parameter with no new one of its name is absorbed or removed, which the named declaration
    /// rule reports, so it is not judged here.
    pub(crate) fn passing_safe_at(&self, at: i64) -> bool {
        self.old.iter().filter(|o| o.position() == at).all(|o| {
            Self::named(self.new, o.name())
                .all(|n| !(self.kind_breaks(o, n) || (o.is_optional() && !n.is_optional())))
        })
    }

    /// Whether a parameter of a settled kind changing to `to` is one of Griffe's incompatible
    /// directions.
    fn breaks(&self, from: &str, to: &str) -> bool {
        matches!(
            (from, to),
            ("positional_only", "keyword_only")
                | ("keyword_only", "positional_only")
                | ("positional", "positional_only" | "keyword_only")
        ) || (to == "keyword_variadic" && from != "keyword_only" && !self.args)
            || (to == "variadic" && from != "positional_only" && !self.kwargs)
    }

    /// Whether an old parameter of an unknown kind, positional-only or positional, changing to
    /// `to` breaks calls whichever of the two it was. Keyword-only breaks both. A `**kwargs` breaks
    /// both unless `*args` takes the positional arguments. Any other kind is not reported.
    fn breaks_unknown(&self, to: &str) -> bool {
        to == "keyword_only" || (to == "keyword_variadic" && !self.args)
    }

    /// Optional in the old function, required in the new one.
    pub(crate) fn became_required(&self) -> Vec<ParamDetail> {
        self.old
            .iter()
            .filter(|o| {
                o.is_optional() && Self::named(self.new, o.name()).any(|n| !n.is_optional())
            })
            .map(|o| ParamDetail::named(o.name()))
            .collect()
    }

    /// Optional in both, neither variadic, with a different default text.
    pub(crate) fn default_changed(&self) -> Vec<ParamDetail> {
        let plain = |p: &Param| {
            p.is_optional() && !matches!(Self::kind(p), "variadic" | "keyword_variadic")
        };
        self.details(|o, n| {
            let (before, after) = (o.default_text(), n.default_text());
            (plain(o) && plain(n) && before != after).then(|| ParamDetail {
                detail: format!(
                    "{}: {} -> {}",
                    o.name(),
                    before.unwrap_or(""),
                    after.unwrap_or("")
                ),
                parameter: o.name().to_string(),
                change: Some((
                    before.unwrap_or("(none)").to_string(),
                    after.unwrap_or("(none)").to_string(),
                )),
            })
        })
    }

    /// Annotated in both with different annotation text, once a name that is an alias of a type is read as that type. Widening to `| None`, `Optional[...]`, `Any`, a class the old one inherits from or
    /// a union that keeps the old members keeps every argument the old annotation accepted, so it
    /// is not reported.
    pub(crate) fn type_changed(&self) -> Vec<ParamDetail> {
        self.details(|o, n| {
            let (from, to) = (o.type_text()?, n.type_text()?);
            let (seen_from, seen_to) = self
                .lineage
                .as_ref()
                .map_or((from.to_string(), to.to_string()), |l| l.seen(from, to));
            let change = Annotation::between(&seen_from, &seen_to)?;
            let widened = change.widens()
                || change.widens_union()
                || change.widens_to_any()
                || change.widens_collection()
                || self
                    .lineage
                    .as_ref()
                    .is_some_and(|lineage| change.widens_to_superclass(lineage));
            (!widened).then(|| ParamDetail {
                detail: format!("{}: {from} -> {to}", o.name()),
                parameter: o.name().to_string(),
                change: Some((from.to_string(), to.to_string())),
            })
        })
    }

    /// Required new parameters whose name did not exist before, other than a positional-only
    /// parameter that takes the position of a positional-only parameter of the old function.
    pub(crate) fn added_required(&self) -> Vec<ParamDetail> {
        self.new
            .iter()
            .filter(|n| !n.is_optional() && Self::named(self.old, n.name()).next().is_none())
            .filter(|n| !Self::renamed_in_place(n, self.old))
            .map(|n| ParamDetail::named(n.name()))
            .collect()
    }

    /// Whether `param` is positional-only and `others` has a positional-only parameter at its
    /// position, so the two are one parameter under two names that no caller can write.
    fn renamed_in_place(param: &Param, others: &[Param]) -> bool {
        Self::kind(param) == "positional_only"
            && others.iter().any(|other| {
                Self::kind(other) == "positional_only" && other.position() == param.position()
            })
    }

    /// The details `grade` reports on each old parameter and every new parameter of its name.
    fn details(&self, grade: impl Fn(&Param, &Param) -> Option<ParamDetail>) -> Vec<ParamDetail> {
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

    /// Griffe's name for the parameter's kind. A kind the page does not settle is stored as
    /// `block`, which is not one of Python's kinds, so it reads as `unknown`.
    fn kind(param: &Param) -> &str {
        match param.kind() {
            kind @ ("positional_only" | "positional" | "keyword_only" | "variadic"
            | "keyword_variadic") => kind,
            _ => "unknown",
        }
    }
}

#[cfg(test)]
#[path = "param.test.rs"]
mod tests;
