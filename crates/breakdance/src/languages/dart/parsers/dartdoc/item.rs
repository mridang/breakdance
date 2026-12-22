//! One member a summary row declares, read with the source its own page shows. A property's row
//! is a getter, a setter or a field by its arrow and by what its page declares; a getter and setter
//! shown as one row declares both. An enum's constant typed by the enum is one of its cases.

use super::page::{Row, TypeText};
use super::site::Site;
use crate::base::html::Brackets;
use crate::languages::dart::types::Types;
use crate::model::{Location, Param, ParamKind};
use std::iter::once;

/// What a member is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Role {
    /// A constructor.
    Constructor,
    /// A method, or a top-level function.
    Method,
    /// A getter.
    Getter,
    /// A setter.
    Setter,
    /// A field, or a top-level variable.
    Field,
    /// A constant.
    Constant,
    /// A case of an enum.
    EnumCase,
}

/// Where a row is listed.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Place {
    /// The entry library's page.
    Library,
    /// A declaration's page that is not an enum's.
    Type,
    /// An enum's page.
    Enum,
    /// An extension's page, whose rows each say they are provided by the extension itself.
    Extension,
}

/// One member of a declaration or of the entry library.
#[derive(Clone, Copy)]
pub(crate) struct Item<'a> {
    /// The row that declares it.
    row: Row<'a>,
    /// The declaration or library that owns it.
    pub(crate) owner: &'a str,
    /// What it is.
    pub(crate) role: Role,
    /// True for the setter that a getter-and-setter row declares beside its getter.
    half: bool,
    /// Where its row is listed.
    place: Place,
    /// The pages it is read against.
    site: &'a Site,
}

impl<'a> Item<'a> {
    /// The arrow of a read-only property (`→`).
    const READ: char = '\u{2192}';
    /// The arrow of a write-only property (`←`).
    const WRITE: char = '\u{2190}';
    /// The arrow of a getter and setter (`↔`).
    const BOTH: char = '\u{2194}';
    /// The badges a member's annotations are read from.
    const LABELS: [&'static str; 3] = ["protected", "visibleForTesting", "internal"];

    /// The members a row declares: none for a row another declaration owns, the setter and then
    /// the getter for a getter-and-setter row its page declares a getter for, otherwise one.
    pub(crate) fn of(row: Row<'a>, owner: &'a str, site: &'a Site, place: Place) -> Vec<Self> {
        let item = |role, half| Self {
            row,
            owner,
            role,
            half,
            place,
            site,
        };
        let declared = site.source(owner, row.shown());
        let getter = declared.is_some_and(|d| Source(d).declares("get", row.shown()));
        let mark = row.signature().and_then(|s| s.written().chars().next());
        let role = match row.section {
            _ if row.borrowed_row() && place != Place::Extension => return vec![],
            "constructors" => Role::Constructor,
            "constants" | "values" => Role::Constant,
            s if !s.ends_with("properties") => Role::Method,
            _ if row.has("final") => Role::Field,
            _ if mark == Some(Self::WRITE) || row.has("no getter") => Role::Setter,
            _ if mark == Some(Self::BOTH) && getter => {
                return vec![item(Role::Setter, true), item(Role::Getter, false)];
            }
            _ if mark == Some(Self::READ) && (declared.is_none() || getter) => Role::Getter,
            _ => Role::Field,
        };
        let case = place == Place::Enum && role == Role::Constant;
        match item(role, false) {
            it if case && it.field().0 == Some(owner) => vec![item(Role::EnumCase, false)],
            it => vec![it],
        }
    }

    /// The member's name: a constructor's from the term's id, where an unnamed one is `new` in
    /// both the `Class.new` and the bare `Class` anchor that dartdoc versions write; any other is
    /// the name without `operator`.
    pub(crate) fn name(&self) -> &'a str {
        match self.role {
            Role::Constructor => self
                .row
                .id()
                .rsplit_once('.')
                .map_or("new", |(_, name)| name),
            _ => self.row.shown().trim_start_matches("operator ").trim(),
        }
    }

    /// True for a member of the entry library.
    pub(crate) fn top(&self) -> bool {
        self.place == Place::Library
    }

    /// True for a field, variable or constant: a member that stores a value.
    pub(crate) fn stored(&self) -> bool {
        matches!(self.role, Role::Field | Role::Constant)
    }

    /// The source the member's own page shows.
    fn source(&self) -> Option<Source<'a>> {
        self.site.source(self.owner, self.name()).map(Source)
    }

    /// Where the source link of the member's own page points.
    pub(crate) fn location(&self) -> Option<Location> {
        let found = self.site.location(self.owner, self.name())?;
        let accessor = matches!(self.role, Role::Getter | Role::Setter);
        // dartdoc writes `#L1` for an accessor it cannot place: the file is right, the line is not.
        let line = found.line.filter(|line| !(accessor && *line == 1));
        Some(Location { line, ..found })
    }

    /// The annotations of the member: the badges that name one, then those its page shows. An
    /// enum case takes only its badges.
    pub(crate) fn annotations(&self) -> Vec<String> {
        let badges = self.row.features().iter().filter(|_| !self.half);
        let badges = badges.filter(|f| Self::LABELS.contains(&f.as_str()));
        let shown = self.source().filter(|_| self.role != Role::EnumCase);
        let shown = shown.map(|s| s.annotations().0).unwrap_or_default();
        let all: Vec<&String> = badges.chain(&shown).collect();
        let first = all
            .iter()
            .enumerate()
            .filter(|(i, a)| !all[..*i].contains(a));
        first.map(|(_, a)| a.to_string()).collect()
    }

    /// True for a constructor that has the `factory` badge, or that its page declares a factory.
    pub(crate) fn factory(&self) -> bool {
        let declared = self.source().is_some_and(|s| s.annotations().1);
        self.role == Role::Constructor && (self.row.has("factory") || declared)
    }

    /// The constructor call an enum value shows, such as `Level(1)`, when its page gives one.
    pub(crate) fn call(&self) -> Option<&'a str> {
        (self.role == Role::EnumCase)
            .then(|| self.row.call())
            .flatten()
    }

    /// The description as `///` lines.
    pub(crate) fn docs(&self) -> Option<String> {
        self.row.docs().filter(|_| !self.half)
    }

    /// True when the row is marked deprecated.
    pub(crate) fn deprecated(&self) -> bool {
        !self.half && self.row.is_deprecated()
    }

    /// The type parameters of a generic member, each as its name and bound.
    pub(crate) fn type_params(&self) -> Vec<(&'a str, Option<&'a str>)> {
        match self.half {
            true => vec![],
            false => self.row.type_params(),
        }
    }

    /// True for a static member: listed in a static section or badged so. A constant of a
    /// declaration is static; no member of the library is.
    pub(crate) fn is_static(&self) -> bool {
        match self.place {
            Place::Library => false,
            _ if self.role == Role::Constant => true,
            _ => self.row.section.starts_with("static") || self.row.has("static"),
        }
    }

    /// True for an abstract member: badged in the class's summary, or its own page's heading says
    /// `abstract`. A method's summary row does not always carry the badge, the page does.
    pub(crate) fn is_abstract(&self) -> bool {
        self.has("abstract") || self.site.is_abstract(self.owner, self.name())
    }

    /// True when the row has the badge, and is not the setter half of a row.
    pub(crate) fn has(&self, badge: &str) -> bool {
        !self.half && self.row.has(badge)
    }

    /// The type a property's arrow shows, when the member is no callable.
    fn arrow(&self) -> Option<&'a str> {
        let typed = !matches!(self.role, Role::Constructor | Role::Method);
        let sig = self.row.signature().filter(|_| typed);
        sig.map(|s| s.text()).filter(|t| !t.is_empty())
    }

    /// The type and the initializer a field's arrow shows, as `const int = 9` writes them.
    pub(crate) fn field(&self) -> (Option<&'a str>, Option<&'a str>) {
        let full = self.arrow().unwrap_or("");
        let (ty, init) = match full.split_once(" = ") {
            Some((ty, init)) => (ty, Some(init)),
            None => (full, None),
        };
        let ty = ty.trim_start_matches("const ").trim();
        ((!ty.is_empty()).then_some(ty), init)
    }

    /// The value of a constant, as the source its own page shows writes it. The arrow of a
    /// constant shows no value for a string, so `field` gives none there.
    pub(crate) fn declared_value(&self) -> Option<String> {
        (self.role == Role::Constant).then_some(())?;
        let source = self.site.source(self.owner, self.row.shown())?;
        Source(source).initializer(self.name())
    }

    /// The return type of a getter or method; a constructor returns its owner.
    pub(crate) fn returns(&self) -> Option<&'a str> {
        let shown = || self.row.returns().map(|t| t.text()).or(self.arrow());
        match self.role {
            Role::Constructor => Some(self.owner),
            Role::Method | Role::Getter => shown(),
            _ => None,
        }
    }

    /// The parameters: a callable's from its signature, a setter's one parameter named by its
    /// page and typed by its arrow, and the half setter's `value`, typed like its getter.
    pub(crate) fn params(&self, types: &Types) -> Vec<Param> {
        let value = |name: String, ty: Option<&str>| Param {
            name,
            kind: ParamKind::Positional,
            ty: ty.map(|t| types.parse(t)),
            optional: false,
            default: None,
        };
        let getter = || self.row.returns().map(|t| t.text()).or(self.arrow());
        let declared = self.site.source(self.owner, self.row.shown()).map(Source);
        let named = declared.and_then(|d| d.setter_param(self.name()));
        match self.role {
            Role::Setter if self.half => vec![value("value".into(), getter())],
            Role::Setter => vec![value(named.unwrap_or_else(|| "value".into()), self.arrow())],
            Role::Constructor | Role::Method | Role::Getter => {
                let params = self.row.params().into_iter();
                params
                    .map(|p| Param {
                        name: p.name().to_string(),
                        kind: match p.named() {
                            true => ParamKind::KeywordOnly,
                            false => ParamKind::Positional,
                        },
                        ty: p.written_type().map(|t| types.parse(&t)),
                        optional: p.optional(),
                        default: p.default(),
                    })
                    .collect()
            }
            _ => vec![],
        }
    }

    /// The types the member's row shows: its return type, a property's arrow and a callable's
    /// parameter types.
    pub(crate) fn types(&self) -> Vec<TypeText<'a>> {
        let callable = matches!(self.role, Role::Constructor | Role::Method | Role::Getter);
        let typed = !matches!(self.role, Role::Constructor | Role::Method);
        let arrow = self.row.signature().filter(|_| typed);
        let params = self.row.params().into_iter().filter(|_| callable);
        let types = self.row.returns().into_iter().chain(arrow);
        let types = types.chain(params.flat_map(|p| p.ty()));
        types.filter(|_| !self.half).collect()
    }
}

/// The source of a declaration as a member's page shows it.
#[derive(Clone, Copy)]
pub(crate) struct Source<'a>(pub(crate) &'a str);

impl<'a> Source<'a> {
    /// Round brackets only, with no string literals, as a parameter list is scanned.
    const PARENS: Brackets = Brackets {
        pairs: &[('(', ')')],
        quotes: &[],
        arrows: &[],
    };

    /// True when the source writes `keyword name` as two words, such as `get name`.
    pub(crate) fn declares(&self, keyword: &str, name: &str) -> bool {
        let words = self
            .0
            .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'));
        let words: Vec<&str> = words.filter(|w| !w.is_empty()).collect();
        words.windows(2).any(|w| w[0] == keyword && w[1] == name)
    }

    /// The value a declaration assigns to `name`, as written: `'dart'` for `const String x =
    /// 'dart';`. None when the source assigns nothing to it.
    pub(crate) fn initializer(&self, name: &str) -> Option<String> {
        let flat = self.0.split_whitespace().collect::<Vec<_>>().join(" ");
        let head = format!("{name} = ");
        let ident = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
        let at = flat
            .match_indices(&head)
            .find(|(at, _)| !flat[..*at].chars().next_back().is_some_and(ident))?
            .0;
        let value = flat[at + head.len()..]
            .trim_end()
            .trim_end_matches(';')
            .trim();
        (!value.is_empty()).then(|| value.to_string())
    }

    /// The parameter name of a setter's declaration, `set name(Type value)`.
    pub(crate) fn setter_param(&self, name: &str) -> Option<String> {
        let flat = self.0.split_whitespace().collect::<Vec<_>>().join(" ");
        let head = format!("set {name}(");
        let open = flat.find(&head)? + head.len() - 1;
        let inner = &flat[open + 1..Self::PARENS.matching_close(&flat, open)?];
        let ident = |c: &char| c.is_alphanumeric() || ['_', '$'].contains(c);
        let last: String = inner.chars().rev().take_while(ident).collect();
        let last: String = last.chars().rev().collect();
        (!last.is_empty()).then_some(last)
    }

    /// The annotations written before the declaration, without the `@` and with their arguments,
    /// and whether the declaration is a `factory`.
    pub(crate) fn annotations(&self) -> (Vec<String>, bool) {
        let (annotations, rest) = Self::leading(self.0.trim_start());
        (
            annotations,
            rest.split_whitespace().next() == Some("factory"),
        )
    }

    /// The annotations at the start of a text, and the text after them.
    fn leading(text: &str) -> (Vec<String>, &str) {
        let Some(after) = text.strip_prefix('@') else {
            return (vec![], text);
        };
        let word = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
        let end = after.find(|c: char| !word(c)).unwrap_or(after.len());
        let rest = after[end..].trim_start();
        let args = match rest.starts_with('(') {
            true => Self::PARENS
                .matching_close(rest, 0)
                .map_or(rest.len(), |c| c + 1),
            false => 0,
        };
        let annotation = format!("{}{}", &after[..end], &rest[..args]);
        let (more, rest) = Self::leading(rest[args..].trim_start());
        let all = once(annotation).filter(|a| !a.is_empty()).chain(more);
        (all.collect(), rest)
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "item.test.rs"]
mod tests;
