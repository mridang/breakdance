//! A change as the PHP rules read it: every symbol both snapshots declare, public or not, in
//! qualified-name order, with the checks that several PHP rules share.

use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;
use crate::ir::vocab::{Modifier, SymbolKind, Visibility};

/// The kinds PHP calls class-like: classes, interfaces and traits.
pub(crate) const CLASS_LIKE: [SymbolKind; 3] =
    [SymbolKind::Class, SymbolKind::Interface, SymbolKind::Trait];

/// One change a PHP rule grades on a symbol: the detail text its message shows and the fields its
/// finding carries. Only the fields the rule sets are filled; the rest stay empty.
pub(crate) struct Graded {
    detail: String,
    code: Option<Code>,
    parameter: Option<String>,
    modifier: Option<String>,
    before: Option<String>,
    after: Option<String>,
}

impl Graded {
    /// A change with the detail text the message shows and no fields yet.
    pub(crate) fn new(detail: impl Into<String>) -> Self {
        Self {
            detail: detail.into(),
            code: None,
            parameter: None,
            modifier: None,
            before: None,
            after: None,
        }
    }

    /// The same change under `code`, for a rule that declares several codes.
    pub(crate) fn code(self, code: Code) -> Self {
        Self {
            code: Some(code),
            ..self
        }
    }

    /// The same change about the parameter called `name`.
    pub(crate) fn parameter(self, name: impl Into<String>) -> Self {
        Self {
            parameter: Some(name.into()),
            ..self
        }
    }

    /// The same change about the modifier `word`.
    pub(crate) fn modifier(self, word: impl Into<String>) -> Self {
        Self {
            modifier: Some(word.into()),
            ..self
        }
    }

    /// The same change with the text before it.
    pub(crate) fn before(self, text: impl Into<String>) -> Self {
        Self {
            before: Some(text.into()),
            ..self
        }
    }

    /// The same change with the text after it.
    pub(crate) fn after(self, text: impl Into<String>) -> Self {
        Self {
            after: Some(text.into()),
            ..self
        }
    }

    /// The same change with the old and the new text.
    pub(crate) fn change(self, before: impl Into<String>, after: impl Into<String>) -> Self {
        self.before(before).after(after)
    }

    /// The hit about `symbol`, the old symbol the change is reported on, carrying these fields.
    fn on(self, symbol: &Symbol) -> Hit {
        let mut hit = Hit::about(symbol, self.detail);
        if let Some(code) = self.code {
            hit = hit.code(code);
        }
        if let Some(word) = self.modifier {
            hit = hit.modifier(word);
        }
        if let Some(name) = self.parameter {
            hit = hit.parameter(name);
        }
        if let Some(text) = self.before {
            hit = hit.before(text);
        }
        if let Some(text) = self.after {
            hit = hit.after(text);
        }
        hit
    }
}

/// The kinds a PHP caller can call: methods, functions and constructors.
const CALLABLE: [SymbolKind; 3] = [
    SymbolKind::Method,
    SymbolKind::Function,
    SymbolKind::Constructor,
];

/// A change as the PHP rules read it. PHP compares every symbol that both snapshots declare,
/// whatever its visibility, and reports it where the old snapshot declares it.
#[derive(Clone, Copy)]
pub(crate) struct PhpChange<'a> {
    change: &'a Change,
}

impl<'a> PhpChange<'a> {
    /// The PHP reading of the change.
    pub(crate) fn of(change: &'a Change) -> Self {
        Self { change }
    }

    /// One hit for each graded change that `grade` finds on an API symbol both snapshots declare,
    /// in qualified-name order and located where the old symbol is declared. A symbol that is not
    /// API is never graded: a private member is not reachable from outside its class.
    pub(crate) fn hits<D: IntoIterator<Item = Graded>>(
        self,
        grade: impl Fn(SymbolPair<'a>) -> D,
    ) -> Vec<Hit> {
        self.change
            .pairs_by_name(|symbol| self.is_api(symbol))
            .into_iter()
            .flat_map(|pair| grade(pair).into_iter().map(move |g| g.on(pair.old)))
            .collect()
    }

    /// Like `hits`, for the callables whose two sides both have a signature.
    pub(crate) fn callable_hits<D: IntoIterator<Item = Graded>>(
        self,
        grade: impl Fn(SymbolPair<'a>) -> D,
    ) -> Vec<Hit> {
        self.hits(|pair| {
            let compared =
                Self::is_callable(pair.old) && pair.old.has_signature() && pair.new.has_signature();
            compared.then(|| grade(pair)).into_iter().flatten()
        })
    }

    /// Whether the symbol is a method, function or constructor.
    pub(crate) fn is_callable(symbol: &Symbol) -> bool {
        Self::is_any(symbol, &CALLABLE)
    }

    /// Whether the symbol has one of the kinds.
    pub(crate) fn is_any(symbol: &Symbol, kinds: &[SymbolKind]) -> bool {
        kinds.iter().any(|&kind| symbol.is_kind(kind))
    }

    /// Whether the callable is marked `@no-named-arguments`, so its callers pass arguments by
    /// position only.
    pub(crate) fn takes_no_names(symbol: &Symbol) -> bool {
        symbol.shape().attribute("ext.no_named_arguments") == Some("true")
    }

    /// Whether the signature binds the classes that implement it: an abstract method, or a method
    /// of an interface. Their implementers must match the declared types exactly.
    pub(crate) fn binds_implementers(self, symbol: &Symbol) -> bool {
        symbol.has_modifier(Modifier::Abstract.as_str())
            || self
                .change
                .base()
                .parent_of(symbol)
                .is_some_and(|owner| owner.is_kind(SymbolKind::Interface))
    }

    /// Whether the symbol is part of the API: a symbol that is not a member is always API, a
    /// public member is, and a protected one is unless its class is final, since nothing can
    /// extend a final class. A private member is never API.
    pub(crate) fn is_api(self, symbol: &Symbol) -> bool {
        Self::exposed(symbol.visibility(), self.owner_is_final(symbol))
    }

    /// Whether a subclass can override the symbol: a method that is not private, of a class that
    /// is not final. An override must accept every parameter the method has.
    pub(crate) fn overridable(self, symbol: &Symbol) -> bool {
        symbol.visibility() != Some(Visibility::Private) && !self.owner_is_final(symbol)
    }

    /// The API rule for a member of the given visibility, whose owner is final or not.
    pub(crate) fn exposed(visibility: Option<Visibility>, owner_final: bool) -> bool {
        match visibility {
            Some(Visibility::Private) => false,
            Some(Visibility::Protected) => !owner_final,
            _ => true,
        }
    }

    /// Whether the symbol has the kind in both snapshots.
    pub(crate) fn stays(pair: SymbolPair<'_>, kind: SymbolKind) -> bool {
        pair.old.is_kind(kind) && pair.new.is_kind(kind)
    }

    /// Whether the type text `wider` accepts every value the type text `narrower` accepts: each
    /// member of `narrower` is a member of `wider`, or `wider` is `mixed`. PHP type names are
    /// case-insensitive, and `?T` is `T|null`.
    pub(crate) fn accepts(wider: &str, narrower: &str) -> bool {
        let wide = Self::members(wider);
        wide.iter().any(|m| m == "mixed")
            || Self::members(narrower).iter().all(|m| wide.contains(m))
    }

    /// Whether `old` is `new` with `null` added, `new|null`, compared without case.
    pub(crate) fn is_null_of(old: &str, new: &str) -> bool {
        old.eq_ignore_ascii_case(&format!("{new}|null"))
    }

    /// Whether the new parameter list keeps the names of the old one wherever both have a
    /// parameter, so every parameter it lost is a trailing one.
    pub(crate) fn kept_in_place(old: &[Param], new: &[Param]) -> bool {
        old.iter().zip(new).all(|(o, n)| o.name() == n.name())
    }

    /// The default value a property reads as: a missing one is `null`.
    pub(crate) fn default_text(value: &str) -> &str {
        if value.is_empty() { "null" } else { value }
    }

    /// Whether two property default values are the same, a missing one counting as `null`.
    pub(crate) fn same_default(old: &str, new: &str) -> bool {
        Self::default_text(old) == Self::default_text(new)
    }

    /// Whether a parameter type change is breaking: any change when `binds` the implementers,
    /// otherwise one where the new type does not accept every value the old one did.
    pub(crate) fn differs(binds: bool, new: &str, old: &str) -> bool {
        binds || !Self::accepts(new, old)
    }

    /// Whether PARAMETER_TYPE_CHANGED reports a parameter whose type goes from `old` to `new`: a
    /// type that is not missing, not `mixed` and not the old one ignoring case, which `differs`.
    pub(crate) fn type_reported(binds: bool, new: &str, old: &str) -> bool {
        !new.is_empty()
            && new != "mixed"
            && !old.eq_ignore_ascii_case(new)
            && Self::differs(binds, new, old)
    }

    /// Whether a parameter type goes from `old` to a `new` one that accepts more: the old type is
    /// written, the new one is missing or different, and it accepts every value the old one did.
    pub(crate) fn widened(new: &str, old: &str) -> bool {
        !old.is_empty()
            && !old.eq_ignore_ascii_case(new)
            && (new.is_empty() || Self::accepts(new, old))
    }

    /// The members of a type text, lowercased, with `?T` read as `t` and `null`.
    fn members(text: &str) -> Vec<String> {
        text.split('|')
            .map(|part| part.trim().to_ascii_lowercase())
            .flat_map(|part| match part.strip_prefix('?') {
                Some(inner) => vec![inner.to_string(), "null".to_string()],
                None => vec![part],
            })
            .collect()
    }

    /// The type as a message shows it: `no type` when the type text is empty.
    pub(crate) fn label(text: &str) -> &str {
        if text.is_empty() { "no type" } else { text }
    }

    /// The type as a finding's field holds it: `(none)` when the type text is empty.
    pub(crate) fn absent(text: &str) -> &str {
        if text.is_empty() { "(none)" } else { text }
    }

    /// Like `hits`, for the symbols that keep the kind and record a type or a value on both
    /// sides, graded on the pair and on the old and the new `(type, value)`.
    pub(crate) fn attribute_hits(
        self,
        kind: SymbolKind,
        grade: impl Fn(SymbolPair<'a>, (&'a str, &'a str), (&'a str, &'a str)) -> Option<Graded>,
    ) -> Vec<Hit> {
        self.hits(
            |pair| match (Self::attribute(pair.old), Self::attribute(pair.new)) {
                (Some(old), Some(new)) if Self::stays(pair, kind) => grade(pair, old, new),
                _ => None,
            },
        )
    }

    /// The type and value of a symbol that has no signature, an absent one read as empty. A
    /// symbol with neither has nothing to compare.
    fn attribute(symbol: &'a Symbol) -> Option<(&'a str, &'a str)> {
        let recorded = symbol.type_text().is_some() || symbol.value_text().is_some();
        (recorded && !symbol.has_signature())
            .then(|| (symbol.written_type(), symbol.value_text().unwrap_or("")))
    }

    /// A symbol of the kind gains the modifier. The detail is the modifier word.
    pub(crate) fn gained(self, kind: SymbolKind, modifier: Modifier) -> Vec<Hit> {
        let word = match modifier {
            Modifier::Readonly => "read-only",
            other => other.as_str(),
        };
        self.hits(|pair| {
            (Self::stays(pair, kind) && pair.gained_modifier(modifier.as_str()))
                .then(|| Graded::new(word).modifier(word))
        })
    }

    /// A symbol changes from one kind to another. The detail is the new kind word.
    pub(crate) fn became(self, from: SymbolKind, to: SymbolKind) -> Vec<Hit> {
        self.hits(|pair| {
            (pair.old.is_kind(from) && pair.new.is_kind(to)).then(|| {
                let before = from.as_str().to_ascii_lowercase();
                let after = to.as_str().to_ascii_lowercase();
                Graded::new(after.clone()).change(before, after)
            })
        })
    }

    /// A symbol that `applies` to is newly marked `@internal`. Its visibility before is the old
    /// access and the new one is `@internal`.
    pub(crate) fn became_internal(self, applies: impl Fn(SymbolPair<'a>) -> bool) -> Vec<Hit> {
        self.hits(|pair| {
            let marked = !pair.old.is_internal() && pair.new.is_internal();
            (applies(pair) && marked).then(|| {
                let before = pair.old.visibility().map_or("(none)", |v| v.as_str());
                Graded::new("@internal").change(before, "@internal")
            })
        })
    }

    /// A symbol of the kind becomes less visible. Only API symbols are compared, so a protected
    /// member of a final class going private is not reported.
    pub(crate) fn narrowed(self, kind: SymbolKind) -> Vec<Hit> {
        self.hits(|pair| match (Self::rank(pair.old), Self::rank(pair.new)) {
            (Some(old), Some(new)) if Self::stays(pair, kind) && new < old => match old {
                2 => {
                    let after = pair.new.visibility().map_or("", |v| v.as_str());
                    Some(Graded::new(format!("public -> {after}")).change("public", after))
                }
                _ => Some(Graded::new("protected -> private").change("protected", "private")),
            },
            _ => None,
        })
    }

    /// A symbol of the kind switches between static and instance. The modifier is `static`: its
    /// removal is the switch to instance and its addition the switch to static.
    pub(crate) fn scope_changed(self, kind: SymbolKind) -> Vec<Hit> {
        self.hits(|pair| {
            let statics = (
                pair.old.has_modifier(Modifier::Static.as_str()),
                pair.new.has_modifier(Modifier::Static.as_str()),
            );
            match statics {
                (true, false) if Self::stays(pair, kind) => {
                    Some(Graded::new("static -> instance").code(Code::ModifierRemoved))
                }
                (false, true) if Self::stays(pair, kind) => {
                    Some(Graded::new("instance -> static").code(Code::ModifierAdded))
                }
                _ => None,
            }
            .map(|graded| graded.modifier(Modifier::Static.as_str()))
        })
    }

    /// Rank of the visibility for narrowing: public 2, protected 1, private 0. Only the three
    /// PHP levels have a rank.
    fn rank(symbol: &Symbol) -> Option<u8> {
        match symbol.visibility() {
            Some(Visibility::Public) => Some(2),
            Some(Visibility::Protected) => Some(1),
            Some(Visibility::Private) => Some(0),
            _ => None,
        }
    }

    /// Whether the class that contains the old symbol is final. A protected member of a final
    /// class is not reachable from outside, so narrowing it to private breaks nobody.
    fn owner_is_final(self, symbol: &Symbol) -> bool {
        self.change
            .base()
            .parent_of(symbol)
            .is_some_and(|owner| owner.has_modifier(Modifier::Final.as_str()))
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "php_change.test.rs"]
mod tests;
