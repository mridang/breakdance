//! The Go page model: the dump records the page readers fill, the object read from one page and the
//! context every declaration is read against.

use std::collections::BTreeMap;

/// The link texts of one object, each mapped to the qualified name it points at.
#[derive(Clone, Default)]
pub struct LinkMap(BTreeMap<String, String>);

impl LinkMap {
    /// Links built from pairs of link text and qualified name. A later pair replaces an earlier one
    /// with the same text.
    pub fn of(pairs: Vec<(String, String)>) -> Self {
        Self(pairs.into_iter().collect())
    }

    /// The qualified name a link text resolves to, if the text was seen as a link.
    pub fn get(&self, text: &str) -> Option<&String> {
        self.0.get(text)
    }
}

/// A whole dump: the module, the build environment and the packages it covers.
#[derive(Clone)]
pub struct Dump {
    /// The module path, empty when the input does not name one.
    pub module: String,
    /// The operating system the dump was built for.
    pub goos: String,
    /// The architecture the dump was built for.
    pub goarch: String,
    /// The build tags the dump was built with.
    pub tags: String,
    /// The packages the dump covers, in input order.
    pub packages: Vec<PackageSpec>,
}

/// One package read from a page, with its types, functions and values.
#[derive(Clone)]
pub struct PackageSpec {
    /// The import path of the package.
    pub import_path: String,
    /// The package name as its page titles it.
    pub name: String,
    /// The overview paragraphs of the package, joined by blank lines.
    pub doc: String,
    /// `public` or `internal`, from the import path.
    pub visibility: String,
    /// The named types of the package, each with its methods.
    pub types: Vec<TypeSpec>,
    /// The package-level functions.
    pub funcs: Vec<FuncSpec>,
    /// The constants and variables.
    pub values: Vec<ValueSpec>,
}

/// One named type: its kind, type parameters, fields, interface members and methods.
#[derive(Clone)]
pub struct TypeSpec {
    /// The type name.
    pub name: String,
    /// `struct`, `interface`, `alias` or `defined`.
    pub kind: String,
    /// The type parameters, with their constraints.
    pub type_params: Vec<NamedSpec>,
    /// The underlying type text of a defined type.
    pub underlying: String,
    /// The aliased type text of an alias.
    pub alias_of: String,
    /// The fields of a struct.
    pub fields: Vec<FieldSpec>,
    /// The embedded interfaces or types of an interface.
    pub embeds: Vec<String>,
    /// The methods an interface declares.
    pub interface_methods: Vec<FuncSpec>,
    /// The methods with this type as receiver.
    pub methods: Vec<FuncSpec>,
    /// The deprecation message, empty when the type is not deprecated.
    pub deprecated: String,
    /// The docstring.
    pub doc: String,
    /// `public` or `internal`.
    pub visibility: String,
}

/// One struct field, with its type, tag and whether it is embedded.
#[derive(Clone)]
pub struct FieldSpec {
    /// The field name, the type name for an embedded field.
    pub name: String,
    /// The field type text.
    pub ty: String,
    /// The struct tag, including its backquotes, or empty.
    pub tag: String,
    /// Whether the field is embedded.
    pub embedded: bool,
    /// The visibility word of the enclosing package.
    pub visibility: String,
}

/// One constant or variable block entry.
#[derive(Clone)]
pub struct ValueSpec {
    /// The name the declaration gives the value.
    pub name: String,
    /// `const` or `var`.
    pub kind: String,
    /// The type text, untyped kind or empty.
    pub ty: String,
    /// The value text after the equals sign, or empty.
    pub value: String,
    /// The deprecation message, empty when not deprecated.
    pub deprecated: String,
    /// The docstring of the block.
    pub doc: String,
    /// The visibility word of the enclosing package.
    pub visibility: String,
}

/// One function or method, with its receiver, signature and docstring.
#[derive(Clone)]
pub struct FuncSpec {
    /// The function or method name.
    pub name: String,
    /// The receiver text, qualified, or empty for a function.
    pub recv: String,
    /// Whether the receiver is a pointer.
    pub ptr_recv: bool,
    /// The signature.
    pub sig: SignatureSpec,
    /// The deprecation message, empty when not deprecated.
    pub deprecated: String,
    /// The docstring.
    pub doc: String,
    /// The visibility word of the enclosing package.
    pub visibility: String,
}

/// A function signature: its type parameters, parameters, results and whether it is variadic.
#[derive(Clone, Default)]
pub struct SignatureSpec {
    /// The type parameters.
    pub type_params: Vec<NamedSpec>,
    /// The parameters in order.
    pub params: Vec<NamedSpec>,
    /// The results in order.
    pub results: Vec<NamedSpec>,
    /// Whether the last parameter is variadic.
    pub variadic: bool,
}

/// A named parameter, result or type parameter, with its type text.
#[derive(Clone, Default)]
pub struct NamedSpec {
    /// The name, empty when the entry is unnamed.
    pub name: String,
    /// The type text.
    pub ty: String,
}

/// The visibility of a package. A path with an `internal` segment is internal, all others public.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    /// Part of the public API.
    Public,
    /// Reachable only from inside its module.
    Internal,
}

impl Visibility {
    /// The visibility of the package at the import path.
    pub fn of_path(path: &str) -> Self {
        if path.split('/').any(|segment| segment == "internal") {
            Self::Internal
        } else {
            Self::Public
        }
    }

    /// The word the dump stores for this visibility.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Internal => "internal",
        }
    }
}

/// The package a declaration is read against: its import path, its visibility and the links
/// resolved on its page.
#[derive(Clone, Copy)]
pub struct Context<'a> {
    /// The import path the names are qualified with.
    pub own: &'a str,
    /// The visibility of the package.
    pub vis: Visibility,
    /// The links resolved on the page, used to qualify type names.
    pub links: &'a LinkMap,
}

/// One documented object on a page, read before its declaration is parsed.
pub struct Object {
    /// The entry kind: `function`, `method`, `type`, `value` or `unknown`.
    pub kind: &'static str,
    /// The object path, the heading's id.
    pub id: String,
    /// The heading's `data-kind` as written.
    pub data_kind: String,
    /// The docstring paragraphs joined by blank lines.
    pub docs: String,
    /// The first declaration block, or none when the object has no declaration.
    pub decl: Option<String>,
    /// Every later declaration block of the object.
    pub extra: Vec<String>,
    /// The links resolved while reading the object's blocks.
    pub links: LinkMap,
}
