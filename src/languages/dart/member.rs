//! The kind of a member row on a `dart doc` page, read from its section and its arrow mark, and the
//! entry each row becomes.

use super::docs::DocLines;
use super::link::{Seen, TypeText};
use super::model::{Ctor, Entry, Flags, Kind, Param, ParamKind, Sig, TypeParam};
use super::row::Row;
use super::signature::{Signature, SourceText};
use super::site::Ctx;

/// The kind of a summary row. A `Pair` is a getter and setter the summary shows as one `↔` row.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum MemberKind {
    /// A constructor.
    Constructor,
    /// A method.
    Method,
    /// A getter.
    Getter,
    /// A setter.
    Setter,
    /// A getter and setter shown as one row.
    Pair,
    /// A field.
    Field,
    /// A constant.
    Constant,
}

impl MemberKind {
    /// The arrow that marks a read-only property (`→`).
    const READ_ONLY: char = '\u{2192}';
    /// The arrow that marks a write-only property (`←`).
    const WRITE_ONLY: char = '\u{2190}';
    /// The arrow that marks a getter and setter pair (`↔`).
    const PAIR: char = '\u{2194}';

    /// The kind of a summary row in section `sec`. A property is read from its arrow mark (`→`
    /// read-only, `←` write-only, `↔` a getter and setter pair) and from what its member page
    /// declares: a field with the `final` badge stays a field, and a read-only row with no declared
    /// getter is a field.
    pub(crate) fn of(
        sec: &str,
        feats: &[String],
        arrow: Option<char>,
        decl_known: bool,
        declares_get: bool,
    ) -> Self {
        match sec {
            "constructors" => Self::Constructor,
            "constants" | "values" => Self::Constant,
            s if s.ends_with("properties") => {
                if feats.iter().any(|f| f == "final") {
                    Self::Field
                } else if arrow == Some(Self::WRITE_ONLY) || feats.iter().any(|f| f == "no getter")
                {
                    Self::Setter
                } else if arrow == Some(Self::PAIR) {
                    if declares_get {
                        Self::Pair
                    } else {
                        Self::Field
                    }
                } else if arrow == Some(Self::READ_ONLY) && (!decl_known || declares_get) {
                    Self::Getter
                } else {
                    Self::Field
                }
            }
            _ => Self::Method,
        }
    }

    /// The kind of the entry a library-level row becomes.
    pub(crate) fn library_kind(self) -> Kind {
        match self {
            Self::Method => Kind::Function,
            Self::Getter | Self::Pair => Kind::Getter,
            Self::Setter => Kind::Setter,
            _ => Kind::Variable,
        }
    }

    /// The kind of the entry a declaration's row becomes. A constant of an enum that is typed by
    /// the enum itself is an enum constant; any other constant is a field.
    pub(crate) fn declaration_kind(self, enum_value: bool) -> Kind {
        match self {
            Self::Constructor => Kind::Constructor,
            Self::Method => Kind::Method,
            Self::Getter | Self::Pair => Kind::Getter,
            Self::Setter => Kind::Setter,
            Self::Field => Kind::Field,
            Self::Constant if enum_value => Kind::EnumConstant,
            Self::Constant => Kind::Field,
        }
    }

    /// The setter that a getter-and-setter row declares: the getter's type, one parameter.
    pub(crate) fn pair_setter(getter: &Entry) -> Entry {
        Entry {
            sig: Sig {
                params: Some(vec![Param {
                    name: "value".into(),
                    kind: ParamKind::RequiredPositional,
                    ty: getter.sig.returns.clone(),
                    default: None,
                }]),
                flags: Flags {
                    is_static: getter.sig.flags.is_static,
                    ..Flags::default()
                },
                declared_in: getter.sig.declared_in.clone(),
                ..Sig::of(Kind::Setter)
            },
            ..Kind::Setter.entry(&getter.name)
        }
    }

    /// The enum constant a row of an enum's values becomes: its name, docs, labels and deprecation.
    pub(crate) fn enum_constant(m: &Entry) -> Entry {
        Entry {
            docs: m.docs.clone(),
            labels: m.labels.clone(),
            sig: Sig {
                deprecated: m.sig.deprecated,
                ..Sig::of(Kind::EnumConstant)
            },
            ..Kind::EnumConstant.entry(&m.name)
        }
    }
}

impl<'a> Row<'a> {
    /// The return type of a member.
    const RETURN_TYPE: &'static str = ".returntype";
    /// The type parameters a member's generic signature declares.
    const TYPE_PARAMETER: &'static str = ".type-parameter";

    /// Reads the row as a member of `owner` in the section `sec`, with the type text it read. A
    /// row that is inherited, or that an extension provides, belongs to another declaration and
    /// gives nothing.
    pub(crate) fn member(
        &self,
        sec: &str,
        owner: &str,
        cx: &Ctx,
    ) -> Option<(MemberKind, Entry, Seen)> {
        if self.is_borrowed() {
            return None;
        }
        let feats = self.features();
        let shown = self.name()?.text();
        let (sig, generic) = self.signatures();
        let (ret, ret_seen) = match self.dt.first(Self::RETURN_TYPE) {
            Some(r) => {
                let (text, seen) = TypeText::new(r).read(cx);
                (Some(text), seen)
            }
            None => (None, Seen::default()),
        };
        let is_static = sec.starts_with("static") || feats.iter().any(|f| f == "static");
        let arrow_mark = sig.and_then(|s| s.text().chars().next());
        let decl = cx
            .member_decl
            .get(&(owner.to_string(), shown.clone()))
            .cloned();
        let declares_get = decl
            .as_deref()
            .is_some_and(|d| SourceText::new(d).declares("get", &shown));
        let kind = MemberKind::of(sec, &feats, arrow_mark, decl.is_some(), declares_get);
        let name = match kind {
            MemberKind::Constructor => self.id().rsplit('.').next().unwrap_or("new").to_string(),
            _ => shown.trim_start_matches("operator ").trim().to_string(),
        };
        let typed_arrow = matches!(
            kind,
            MemberKind::Getter
                | MemberKind::Setter
                | MemberKind::Pair
                | MemberKind::Field
                | MemberKind::Constant
        );
        let (arrow, arrow_seen) = match sig.filter(|_| typed_arrow) {
            Some(s) => {
                let (text, seen) = TypeText::new(s.node()).read(cx);
                ((!text.is_empty()).then_some(text), seen)
            }
            None => (None, Seen::default()),
        };
        let base = self.common(Kind::Member.entry(&name), &feats, generic, is_static);
        let (entry, shape_seen) = match kind {
            MemberKind::Setter => (setter(base, decl.as_deref(), &name, arrow), Seen::default()),
            MemberKind::Constructor
            | MemberKind::Method
            | MemberKind::Getter
            | MemberKind::Pair => routine(base, kind, owner, sig, ret, arrow, &feats, cx),
            MemberKind::Field | MemberKind::Constant => {
                (field(base, kind, &feats, arrow), Seen::default())
            }
        };
        Some((kind, entry, Seen::all([ret_seen, arrow_seen, shape_seen])))
    }

    /// Adds what every member shares: its docs, deprecation, annotations, type parameters and the
    /// static and abstract badges.
    fn common(
        &self,
        e: Entry,
        feats: &[String],
        generic: Option<Signature<'a>>,
        is_static: bool,
    ) -> Entry {
        let docs = self.summary().map(|d| DocLines::new(&d).render());
        let labels = feats
            .iter()
            .filter(|f| matches!(f.as_str(), "protected" | "visibleForTesting" | "internal"))
            .cloned()
            .collect();
        let deprecated = self.is_deprecated() || feats.iter().any(|f| f == "deprecated");
        let is_abstract = feats.iter().any(|f| f == "abstract");
        let type_params = generic
            .map(|g| TypeParam::read_in(&g.node(), Self::TYPE_PARAMETER))
            .unwrap_or_default();
        Entry { docs, labels, ..e }.map_sig(|s| Sig {
            deprecated,
            type_params,
            flags: Flags {
                is_static,
                is_abstract,
                ..s.flags
            },
            ..s
        })
    }
}

/// Fills the one parameter of a setter, named by its declaration when one is known and typed by
/// the setter's arrow.
fn setter(e: Entry, decl: Option<&str>, name: &str, arrow: Option<String>) -> Entry {
    let pname = decl
        .and_then(|d| SourceText::new(d).setter_param(name))
        .unwrap_or_else(|| "value".to_string());
    e.map_sig(|s| Sig {
        params: Some(vec![Param {
            name: pname,
            kind: ParamKind::RequiredPositional,
            ty: arrow,
            default: None,
        }]),
        ..s
    })
}

/// Fills a callable: its parameters and return type, and for a constructor whether it is a
/// factory. A constructor returns its owner. The type text the parameters read is returned too.
#[allow(clippy::too_many_arguments)]
fn routine(
    e: Entry,
    kind: MemberKind,
    owner: &str,
    sig: Option<Signature<'_>>,
    ret: Option<String>,
    arrow: Option<String>,
    feats: &[String],
    cx: &Ctx,
) -> (Entry, Seen) {
    let (params, seen) = match sig {
        Some(s) => s.params(cx),
        None => (vec![], Seen::default()),
    };
    let returns = if kind == MemberKind::Constructor {
        Some(owner.to_string())
    } else {
        ret.or(arrow)
    };
    let ctor = (kind == MemberKind::Constructor).then(|| {
        if feats.iter().any(|f| f == "factory") {
            Ctor::Factory
        } else {
            Ctor::Generative
        }
    });
    let e = e.map_sig(|s| Sig {
        params: Some(params),
        returns,
        ctor: ctor.or(s.ctor),
        ..s
    });
    (e, seen)
}

/// Fills a field or a constant: its type and initializer, and its const, static, final and late
/// badges.
fn field(e: Entry, kind: MemberKind, feats: &[String], arrow: Option<String>) -> Entry {
    let full = arrow.unwrap_or_default();
    let (ty, init) = match full.split_once(" = ") {
        Some((t, i)) => (t.to_string(), Some(i.to_string())),
        None => (full, None),
    };
    let ty = ty.trim_start_matches("const ").trim().to_string();
    let is_constant = kind == MemberKind::Constant;
    e.map_sig(|s| Sig {
        ty: (!ty.is_empty()).then_some(ty),
        init,
        flags: Flags {
            is_static: s.flags.is_static || is_constant,
            is_const: is_constant,
            is_final: feats.iter().any(|f| f == "final"),
            is_late: feats.iter().any(|f| f == "late"),
            ..s.flags
        },
        ..s
    })
}

#[cfg(test)]
#[path = "member.test.rs"]
mod tests;
