//! The .NET page model: the type and member items the DocFX pages yield, and the raw node records
//! the snapshot builder reads.

use std::collections::BTreeMap;

/// A type or member as its DocFX page yields it. A type carries its members; a member has an
/// empty `members` list.
pub(crate) struct Item {
    /// The kind: a type kind (`class`, `enum`, ...) or a member kind (`method`, `field`, ...).
    /// Empty when a member sits under a section the reader does not know.
    pub(crate) kind: &'static str,
    /// The uid of the type or member, or the declaration text of an enum case.
    pub(crate) path: String,
    /// The base types of a type, root first.
    pub(crate) bases: Vec<String>,
    /// The docs of the type or member, when the page has them.
    pub(crate) docs: Option<String>,
    /// The C# facts the page carries for the item.
    pub(crate) sig: Sig,
    /// The members of a type, in page order.
    pub(crate) members: Vec<Item>,
}

/// What a page item carries beyond the shared fields. A member leaves the page-level fields
/// empty, and an enum case row has no `uid`.
#[derive(Default)]
pub(crate) struct Sig {
    /// The uid, when the item has one.
    pub(crate) uid: Option<String>,
    /// The C# declaration text.
    pub(crate) decl: String,
    /// The type parameter names of the item.
    pub(crate) tparams: Vec<String>,
    /// The namespace of a type.
    pub(crate) namespace: String,
    /// The assembly of a type, without its `.dll`.
    pub(crate) assembly: String,
    /// The interfaces a type implements, as uids.
    pub(crate) implements: Vec<String>,
    /// The link table of the type's page.
    pub(crate) links: Links,
}

/// The link text of a type page mapped to the uid it points at.
#[derive(Default)]
pub(crate) struct Links(BTreeMap<String, String>);

impl Links {
    /// The links from `(text, uid)` pairs in page order. When two pairs share a text, the first
    /// one wins.
    pub(crate) fn new(pairs: Vec<(String, String)>) -> Self {
        Self(pairs.into_iter().rev().collect())
    }

    /// The uid a link text resolves to, when a link on the page names it.
    pub(crate) fn get(&self, text: &str) -> Option<&str> {
        self.0.get(text).map(String::as_str)
    }
}

/// A parameter's extension facts: its name, modifier, receiver flag and nullability.
#[derive(Clone)]
pub(crate) struct ParamExt {
    /// The parameter name.
    pub(crate) name: String,
    /// The C# modifier keyword (`ref`, `out`, `in`, `params`, `this`), when present.
    pub(crate) modifier: Option<String>,
    /// Whether the parameter is the receiver of an extension method.
    pub(crate) this: bool,
    /// Whether the parameter's type is nullable, when known.
    pub(crate) nullable: Option<bool>,
}

/// A type parameter reference by name.
pub(crate) struct TpId {
    /// The type parameter name.
    pub(crate) id: String,
}

/// An attribute read from a declaration: its type name as the JSON path spells it, and its
/// arguments as text.
pub(crate) struct RawAttr {
    /// The attribute type name, such as `System.ObsoleteAttribute`.
    pub(crate) ty: String,
    /// The attribute arguments, in order.
    pub(crate) arguments: Vec<AttrArg>,
}

/// One attribute argument as its text: a string without its quotes, an enum by its member name.
pub(crate) struct AttrArg {
    /// The argument text.
    pub(crate) value: String,
}

/// A parameter record of a raw node: its name and its type object.
#[derive(Clone)]
pub(crate) struct RawParam {
    /// The parameter name.
    pub(crate) id: String,
    /// The parameter's type, when known.
    pub(crate) ty: Option<TypeObj>,
}

/// A return record of a raw node: its type object.
pub(crate) struct RawReturn {
    /// The return type, when known.
    pub(crate) ty: Option<TypeObj>,
}

/// A type object: its CLR uid and its displayed text in each language.
#[derive(Clone)]
pub(crate) struct TypeObj {
    /// The CLR uid of the type.
    pub(crate) uid: String,
    /// The displayed text of the type.
    pub(crate) full_name: Vec<Lang>,
}

/// A piece of text in one language.
#[derive(Clone, Default)]
pub(crate) struct Lang {
    /// The language name, `csharp` for every .NET text.
    pub(crate) lang: String,
    /// The text.
    pub(crate) value: String,
}

impl Lang {
    /// A C# declaration or type text.
    pub(crate) fn csharp(value: &str) -> Self {
        Self {
            lang: "csharp".into(),
            value: value.into(),
        }
    }
}

/// The syntax of a raw node: its declaration text, parameters, return and type parameters.
#[derive(Default)]
pub(crate) struct Syntax {
    /// The declaration text, one entry per language.
    pub(crate) content: Vec<Lang>,
    /// The parameters, in declaration order.
    pub(crate) parameters: Vec<RawParam>,
    /// The return record, when the member returns a value.
    pub(crate) ret: Option<RawReturn>,
    /// The type parameters of the node.
    pub(crate) type_params: Vec<TpId>,
}

/// One raw node: a type or a member, with the members nested under a type.
#[derive(Default)]
pub(crate) struct Node {
    /// The uid of the node.
    pub(crate) uid: String,
    /// The DocFX kind of the node.
    pub(crate) kind: String,
    /// The uid of the enclosing type, when the node has one.
    pub(crate) parent: Option<String>,
    /// The uid of the namespace, when the type names one.
    pub(crate) namespace: Option<String>,
    /// The declaration syntax.
    pub(crate) syntax: Option<Syntax>,
    /// The members nested under the node.
    pub(crate) children: Vec<Node>,
    /// The attributes written in front of the declaration.
    pub(crate) attributes: Vec<RawAttr>,
    /// The base types, root first.
    pub(crate) inheritance: Vec<String>,
    /// The interfaces the node implements, as uids.
    pub(crate) implements: Vec<String>,
    /// The assemblies the node belongs to.
    pub(crate) assemblies: Vec<String>,
    /// The summary docs, when present.
    pub(crate) summary: Option<String>,
    /// Whether the member is an extension method.
    pub(crate) is_extension_method: bool,
    /// Set for HTML input, which does not render enum member values.
    pub(crate) values_unrendered: bool,
}
