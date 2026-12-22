//! The typed page model: what a mkdocstrings-python object is once read. Each object keeps its
//! name, labels, docstring, the fields its kind carries and its members keyed by name. Annotations
//! and defaults stay text. Each object also keeps the place it is defined in: the one its source
//! block names, its container's file, or the file its module's dotted path gives.

use crate::base::html::Entry;
use crate::model::Location;
use anyhow::{Result, bail};
use std::collections::BTreeMap;

/// Where an object is defined, and how that is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// The file and line the object's own source block names.
    Exact(Location),
    /// A file the page names without a line: the object's source block gives no line numbers, the
    /// object has no source block and sits in a container whose file the page names, or a
    /// module's derived file is confirmed by the file a member's source block names.
    File(String),
    /// The file a module's dotted path gives by Python's layout convention, for a module or a
    /// member of one whose page names no file.
    Derived(String),
    /// A file known as `File` or `Derived`, with the line a source listing on the page declares
    /// the object on.
    Numbered {
        /// The file and the line.
        location: Location,
        /// Whether the file is derived.
        derived: bool,
    },
}

impl Place {
    /// The place of a module the pages name no file for: `a/b/__init__.py` for a top-level module
    /// or one that holds modules, `a/b.py` for any other module.
    pub(super) fn module(path: &str, package: bool) -> Self {
        let dir = path.replace('.', "/");
        let package = package || !path.contains('.');
        Place::Derived(if package {
            format!("{dir}/__init__.py")
        } else {
            format!("{dir}.py")
        })
    }

    /// This place, named rather than derived when a member's source block names a file the
    /// derived one ends with, such as `src/pkg/mod.py` for `pkg/mod.py`: the member is defined in
    /// the module, so its file confirms the convention and gives the module's full path.
    pub(super) fn confirmed(self, named: Vec<&Place>) -> Self {
        let Place::Derived(derived) = &self else {
            return self;
        };
        let suffix = format!("/{derived}");
        named
            .into_iter()
            .map(Place::file)
            .find(|file| *file == derived || file.ends_with(&suffix))
            .map_or(self.clone(), |file| Place::File(file.to_string()))
    }

    /// The file this place names.
    fn file(&self) -> &str {
        match self {
            Place::Exact(location) | Place::Numbered { location, .. } => &location.file,
            Place::File(file) | Place::Derived(file) => file,
        }
    }

    /// The place a member without a source block of its own takes from its container: the
    /// container's file, derived when the container's is. A package's `__init__.py` is no place
    /// for a member whose page names none, since the package re-exports members that other files
    /// define, so such a member has no place.
    pub(super) fn inner(&self) -> Option<Self> {
        match self {
            Place::Exact(location)
            | Place::Numbered {
                location,
                derived: false,
            } => Some(Place::File(location.file.clone())),
            Place::Derived(file) if file.ends_with("__init__.py") => None,
            other => Some(other.clone()),
        }
    }

    /// The location a symbol records: no line when the page names none.
    pub(super) fn location(&self) -> Location {
        match self {
            Place::Exact(location) | Place::Numbered { location, .. } => location.clone(),
            Place::File(file) | Place::Derived(file) => Location {
                linked: false,
                file: file.clone(),
                line: None,
            },
        }
    }

    /// Whether the file is derived from the module's dotted path rather than named by the page.
    pub(super) fn derived(&self) -> bool {
        matches!(
            self,
            Place::Derived(_) | Place::Numbered { derived: true, .. }
        )
    }

    /// This place on `line`. A place that already names a line keeps it.
    pub(super) fn on(self, line: u32) -> Self {
        let (file, derived) = match self {
            Place::File(file) => (file, false),
            Place::Derived(file) => (file, true),
            placed => return placed,
        };
        Place::Numbered {
            location: Location {
                linked: false,
                file,
                line: Some(line),
            },
            derived,
        }
    }
}

/// The signature a page entry carries, as the dialect reads it: a callable's parameters and return
/// type, or an attribute's annotation and value.
#[derive(Default)]
pub(super) struct PySig {
    /// The parameters of a callable, in declaration order.
    pub(super) params: Vec<Parameter>,
    /// The return type of a callable, or of a property.
    pub(super) returns: Option<String>,
    /// The annotation of an attribute.
    pub(super) annotation: Option<String>,
    /// The value of an attribute.
    pub(super) value: Option<String>,
}

/// The kind of a parameter, as a rendered signature marks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ArgKind {
    /// A parameter that can be passed by position or by keyword.
    PositionalOrKeyword,
    /// A parameter before the `/` marker, passed only by position.
    PositionalOnly,
    /// A parameter after the `*` marker, passed only by keyword.
    KeywordOnly,
    /// A `*args` parameter.
    VariadicPositional,
    /// A `**kwargs` parameter.
    VariadicKeyword,
    /// A parameter of a function whose page shows no source block, passed by position or by
    /// keyword, or only by position. The page's heading drops the `/` marker, so the page cannot
    /// tell the two apart: a rule compares it only in a direction that breaks both.
    Unknown,
}

impl ArgKind {
    /// The name the adapter records for this kind in a symbol's `ext`.
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::PositionalOrKeyword => "positional or keyword",
            Self::PositionalOnly => "positional-only",
            Self::KeywordOnly => "keyword-only",
            Self::VariadicPositional => "variadic positional",
            Self::VariadicKeyword => "variadic keyword",
            Self::Unknown => "unknown",
        }
    }
}

/// One parameter of a rendered signature. Its annotation and default stay text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Parameter {
    /// The parameter's name, without its `*` or `**` marker.
    pub(super) name: String,
    /// How the parameter is passed.
    pub(super) kind: ArgKind,
    /// The annotation as written, when the signature gives one.
    pub(super) annotation: Option<String>,
    /// The default as written, when the signature gives one.
    pub(super) default: Option<String>,
}

/// What an object is, with the fields its kind carries.
pub(super) enum Item {
    /// A module.
    Module,
    /// A class, with the bases it names as written.
    Class {
        /// The base classes, as the page writes them.
        bases: Vec<String>,
    },
    /// A function, method, constructor or property.
    Function {
        /// The parameters, with the receiver first when the object is a method.
        parameters: Vec<Parameter>,
        /// The return type as written, if any.
        returns: Option<String>,
    },
    /// A module or class attribute.
    Attribute {
        /// The annotation as written, if any.
        annotation: Option<String>,
        /// The value as written, if any.
        value: Option<String>,
    },
}

impl Item {
    /// The item a placed entry of a known kind becomes.
    fn from_entry(e: &Entry<PySig>) -> Result<Self> {
        Ok(match e.kind {
            "module" => Item::Module,
            "class" => Item::Class {
                bases: e.bases.clone(),
            },
            "function" => Item::Function {
                parameters: e.sig.params.clone(),
                returns: e.sig.returns.clone(),
            },
            "attribute" => Item::Attribute {
                annotation: e.sig.annotation.clone(),
                value: e.sig.value.clone(),
            },
            other => bail!("python page object `{}` has unknown kind `{other}`", e.path),
        })
    }

    /// The kind's name, as the page's layout names it.
    pub(super) fn kind_name(&self) -> &'static str {
        match self {
            Item::Module => "module",
            Item::Class { .. } => "class",
            Item::Function { .. } => "function",
            Item::Attribute { .. } => "attribute",
        }
    }

    /// The bases a class names, as written. Other items have none.
    pub(super) fn bases(&self) -> &[String] {
        match self {
            Item::Class { bases } => bases,
            _ => &[],
        }
    }
}

/// The label of a class whose source declares it with `total=False`, which makes every key of a
/// typed dictionary optional. The page's signature shows a class's bases but not its keywords.
pub(super) const NOT_TOTAL: &str = "not-total";

/// One object read from a page.
pub(super) struct Object {
    /// The last segment of the object's dotted path.
    pub(super) name: String,
    /// The labels the page gives the object (`property`, `classmethod`, ...).
    pub(super) labels: Vec<String>,
    /// The docstring as rendered text, if the object has one.
    pub(super) docs: Option<String>,
    /// What the object is, with the fields its kind carries.
    pub(super) item: Item,
    /// Members keyed by name. A name read twice keeps the later entry.
    pub(super) members: BTreeMap<String, Object>,
    /// Where the object is defined, when the page or the module's dotted path says.
    pub(super) place: Option<Place>,
    /// Whether the object is a package's re-export of an object another module defines.
    pub(super) reexport: bool,
}

impl Object {
    /// The typed object for the entry placed at the dotted `path`, with its members converted the
    /// same way. Its place is the one `places` holds for the path; failing that, a module's is
    /// derived from its path and any other object takes the place its container's members get.
    pub(super) fn from_entry(
        e: &Entry<PySig>,
        path: &str,
        container: Option<&Place>,
        places: &BTreeMap<String, Place>,
    ) -> Result<Self> {
        let item = Item::from_entry(e)?;
        let package = e.members.iter().any(|c| c.kind == "module");
        let place = places.get(path).cloned().or_else(|| match &item {
            Item::Module => {
                let own = e.members.iter().filter(|c| c.kind != "module");
                let named = own.filter_map(|c| places.get(&format!("{path}.{}", c.name)));
                Some(Place::module(path, package).confirmed(named.collect()))
            }
            _ => container.and_then(Place::inner),
        });
        let named: BTreeMap<&str, &Entry<PySig>> =
            e.members.iter().map(|c| (c.name.as_str(), c)).collect();
        let members = named
            .into_iter()
            .map(|(n, c)| {
                let member = Object::from_entry(c, &format!("{path}.{n}"), place.as_ref(), places)?;
                Ok((n.to_string(), member))
            })
            .collect::<Result<_>>()?;
        Ok(Object {
            name: e.name.clone(),
            labels: e.labels.clone(),
            docs: e.docs.clone(),
            item,
            members,
            place,
            reexport: false,
        })
    }

    /// Puts each object below `path` that `lines` holds a line for on that line. `path` is this
    /// object's dotted path, and `lines` is keyed by dotted path.
    pub(super) fn number(&mut self, path: &str, lines: &BTreeMap<String, u32>) {
        if let Some(line) = lines.get(path) {
            self.place = self.place.take().map(|place| place.on(*line));
        }
        for (name, member) in &mut self.members {
            member.number(&format!("{path}.{name}"), lines);
        }
    }

    /// This object as a package lists it when it only re-exports it: in the package's own place,
    /// marked as a re-export. It keeps what its page shows, which is what the object was when the
    /// package defined it, so the rules can compare the two, and the docstring is left to the
    /// defining module.
    pub(super) fn reexported(self, place: Option<Place>) -> Self {
        Object {
            docs: None,
            place,
            reexport: true,
            ..self
        }
    }

    /// Whether the object carries `label`.
    pub(super) fn has_label(&self, label: &str) -> bool {
        self.labels.iter().any(|l| l == label)
    }
}

#[cfg(test)]
#[path = "model.test.rs"]
mod tests;
