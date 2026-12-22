//! Builds the .NET snapshot from the type pages. Each page gives its type, nested under the page
//! whose uid encloses it, and each member heading or enum case row a member; a delegate instead
//! takes its `Invoke` signature. Visibility is the effective one, nullability comes from `?` and
//! the nullable context, and a later symbol with an id already taken is dropped.

use super::decl::{Decl, Param as CParam};
use super::parsers::docfx::page::{Entry, TypePage};
use super::types::Types;
use crate::base::convert::{Ext, Scope, SnapshotBuilder};
use crate::model::{
    Kind, Location, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype, Symbol,
    TypeParam, Unresolved, Visibility,
};
use serde_json::{Value, json};
use std::cmp::min_by_key;
use std::iter::{once, successors};

/// One parameter of a callable: the model's parameter, its part of the member id, and the C#
/// keywords its ext entry records.
struct Arg {
    /// The parameter as the model holds it.
    param: Param,
    /// The parameter's part of the member id: its CLR type, after any by-reference keyword.
    id: String,
    /// The by-reference keyword, such as `ref` or `params`.
    modifier: Option<String>,
    /// True for the receiver of an extension method.
    this: bool,
}

/// One conversion: the type pages, and the type reader their uids make.
pub(crate) struct Conversion<'a> {
    /// The type pages, in input order.
    pages: &'a [TypePage],
    /// Reads type text against the pages' uids and the package.
    types: Types,
}

impl<'a> Conversion<'a> {
    /// The base types every class, struct or enum has, which no `extends` names.
    const ROOTS: [&'static str; 3] = ["System.Object", "System.ValueType", "System.Enum"];

    /// The conversion of the pages; the package is the first assembly a page names.
    pub(crate) fn new(pages: &'a [TypePage]) -> Self {
        let package = pages.iter().find_map(TypePage::assembly).unwrap_or("");
        let kinds = pages.iter().map(|p| (p.uid().to_string(), p.kind()));
        Self {
            types: Types::new(package, kinds),
            pages,
        }
    }

    /// The snapshot of the pages, with `source` as its source and `note` among its notes.
    pub(crate) fn snapshot(&self, source: SourceInfo, note: Unresolved) -> Snapshot {
        let (symbols, notes): (Vec<Vec<Symbol>>, Vec<Vec<Unresolved>>) =
            self.pages.iter().map(|page| self.of_type(page)).unzip();
        SnapshotBuilder::new("dotnet", self.types.package())
            .source(source)
            .symbols(symbols.into_iter().flatten())
            .notes(notes.into_iter().flatten().chain([note]))
            .drop_later_duplicates("duplicate symbol id, later occurrence dropped")
            .keep_duplicate_notes()
            .build()
    }

    /// The last page read for a uid.
    fn page(&self, uid: &str) -> Option<&'a TypePage> {
        self.pages.iter().rev().find(|p| p.uid() == uid)
    }

    /// The page of the type that encloses a page: the longest uid read that the page's uid
    /// continues with a dot.
    fn parent(&self, page: &TypePage) -> Option<&'a TypePage> {
        let uid = page.uid();
        let enclosing = self.pages.iter().map(TypePage::uid).filter(|u| {
            uid.len() > u.len() && uid.starts_with(u) && uid[u.len()..].starts_with('.')
        });
        self.page(enclosing.max_by_key(|u| u.len())?)
    }

    /// The page and the pages that enclose it, innermost first.
    fn chain(&self, page: &'a TypePage) -> Vec<&'a TypePage> {
        successors(Some(page), |p| self.parent(p)).collect()
    }

    /// The type parameters in reach of a type: its enclosing types', outermost first, then its
    /// own, each by position.
    fn scope(&self, page: &'a TypePage) -> Scope {
        let chain = self.chain(page).into_iter().rev();
        let names: Vec<&str> = chain
            .flat_map(|p| p.tparams().iter().map(String::as_str))
            .collect();
        Scope::default().with_type_params(&names)
    }

    /// The nullable context of a type, its own or else its enclosing type's.
    fn context(&self, page: &TypePage) -> Option<u8> {
        let of = |p: &TypePage| Decl::new(p.decl()).attributes().context();
        of(page).or_else(|| self.parent(page).and_then(of))
    }

    /// The access keyword of a type as written, else the C# default: `private` when nested and
    /// `internal` otherwise. The flag says the default was used.
    fn access(&self, page: &TypePage) -> (String, bool) {
        match Decl::new(page.decl()).access {
            Some(access) => (access, false),
            None if self.parent(page).is_some() => ("private".into(), true),
            None => ("internal".into(), true),
        }
    }

    /// The model visibility of an access keyword.
    fn visibility_of(access: &str) -> Visibility {
        match access {
            "public" => Visibility::Public,
            "protected" | "protected internal" => Visibility::Protected,
            "internal" => Visibility::Internal,
            "private" | "private protected" => Visibility::Private,
            _ => Visibility::Unknown,
        }
    }

    /// The narrower of two visibilities; on a tie, the first.
    fn narrower(first: Visibility, second: Visibility) -> Visibility {
        let rank = |v: &Visibility| match v {
            Visibility::Public => 3,
            Visibility::Protected => 2,
            Visibility::Internal => 1,
            _ => 0,
        };
        min_by_key(first, second, rank)
    }

    /// The effective visibility of a type: its own, narrowed by every enclosing type's.
    fn visibility(&self, page: &'a TypePage) -> Visibility {
        let chain = self.chain(page).into_iter();
        chain
            .map(|p| Self::visibility_of(&self.access(p).0))
            .reduce(Self::narrower)
            .unwrap_or(Visibility::Unknown)
    }

    /// The symbols of one page: the type, then its members.
    fn of_type(&self, page: &'a TypePage) -> (Vec<Symbol>, Vec<Unresolved>) {
        let (members, notes) = self.members(page);
        (once(self.type_symbol(page)).chain(members).collect(), notes)
    }

    /// The symbol of a page's type: its kind, visibility, keywords, type parameters, supertypes,
    /// attributes and ext entries. A delegate carries its `Invoke` signature.
    fn type_symbol(&self, page: &'a TypePage) -> Symbol {
        let decl = Decl::new(page.decl());
        let attrs = decl.attributes();
        let parent = self.parent(page).map(TypePage::uid);
        let (access, defaulted) = self.access(page);
        let kind = match page.kind() {
            "class" => Kind::Class,
            "struct" => Kind::Struct,
            "interface" => Kind::Interface,
            "enum" => Kind::Enum,
            _ => Kind::Other,
        };
        let scope = self.scope(page);
        let (bases, implements) = (page.bases(), page.implements());
        let base = bases.iter().rfind(|b| !Self::ROOTS.contains(&b.as_str()));
        let interface = kind == Kind::Interface;
        let rel = if interface { "extends" } else { "implements" };
        let interfaces = implements.iter().filter(|_| kind != Kind::Enum);
        let supertypes = (base.map(|b| ("extends", b)).into_iter())
            .chain(interfaces.map(|i| (rel, i)))
            .map(|(relation, uid)| Supertype {
                relation: relation.into(),
                ty: self.types.parse(&Types::clr(uid, &scope), &scope),
            })
            .collect();
        let own = page.uid();
        let name = parent
            .and_then(|p| own.strip_prefix(p)?.strip_prefix('.'))
            .unwrap_or_else(|| own.rsplit('.').next().unwrap_or(own));
        let symbol = Symbol {
            parent: parent.map(String::from),
            visibility: self.visibility(page),
            signature: self.invoke(page),
            modifiers: decl.modifiers.clone(),
            type_params: self.type_params(page.tparams(), &decl, &scope),
            supertypes,
            deprecated: attrs.deprecation(),
            internal: attrs.hidden(),
            docs: page.docs().map(String::from),
            annotations: attrs.annotations(),
            location: page.location(),
            ..Symbol::new(own, kind, name.split('`').next().unwrap_or(name))
        };
        let (enumeration, listed) = (kind == Kind::Enum, !implements.is_empty());
        Ext::new()
            .text_opt("namespace", page.namespace())
            .when(access != "public", "accessibility", json!(access))
            .flag("default_visibility", defaulted)
            .text("kind", page.kind())
            .text("visibility", access)
            .flag("record", decl.rest.starts_with("record "))
            .text_opt("baseType", bases.iter().rfind(|b| *b != "System.Object"))
            .when(listed, "interfaces", json!(implements))
            .when(enumeration, "underlying_type", json!(decl.underlying()))
            .flag("flags", enumeration && attrs.flags())
            .flag("delegate", page.kind() == "delegate")
            .flag("interfaces_flattened", !enumeration && listed)
            .text("source", "html")
            .apply(symbol)
    }

    /// The type parameters `names` of a declaration, with the bounds its `where` clauses give
    /// and the variance at each position.
    fn type_params(&self, names: &[String], decl: &Decl<'_>, scope: &Scope) -> Vec<TypeParam> {
        let (clauses, variance) = (decl.constraints(), decl.variance());
        let bounds = |name: &String| -> Vec<_> {
            let clause = clauses.iter().find(|(n, _)| n == name);
            let texts = clause.map_or(&[][..], |(_, bounds)| bounds);
            texts.iter().map(|b| self.types.bound(b, scope)).collect()
        };
        names
            .iter()
            .enumerate()
            .map(|(at, name)| TypeParam {
                name: name.clone(),
                bounds: bounds(name),
                variance: variance.get(at).cloned().flatten(),
                default: None,
            })
            .collect()
    }

    /// The signature of a delegate's `Invoke`, when its declaration gives one.
    fn invoke(&self, page: &'a TypePage) -> Option<Signature> {
        let (content, ret) = Decl::new(page.decl()).invoke()?;
        let shown = Self::shown(page, &[]);
        let (scope, context) = (self.scope(page), self.context(page));
        let uid = format!("{}.Invoke", page.uid());
        let args = self.args(page, &uid, &Decl::new(&content), (&shown, &scope), context);
        let returns = (!ret.is_empty() && ret != "void")
            .then(|| Types::uid(&ret, page.links(), &shown))
            .filter(|uid| uid != "System.Void")
            .map(|uid| self.types.reference(&uid, &ret, &scope, context));
        Some(Signature {
            params: args.into_iter().map(|a| a.param).collect(),
            returns,
            throws: vec![],
        })
    }

    /// The names a page's type text is resolved with: the type's own type parameters, then the
    /// member's.
    fn shown(page: &TypePage, tparams: &[String]) -> Scope {
        let all = page.tparams().iter().chain(tparams);
        Scope::of_names(&all.map(String::as_str).collect::<Vec<_>>())
    }

    /// The member symbols of a page, and a note for each member under a section not read. A
    /// delegate has none, and compiler-generated members, whose names hold `<` or `$`, are left
    /// out.
    fn members(&self, page: &'a TypePage) -> (Vec<Symbol>, Vec<Unresolved>) {
        let delegate = page.kind() == "delegate";
        let entries = page.members().into_iter().filter(|_| !delegate);
        let (known, skipped): (Vec<Entry<'_>>, Vec<Entry<'_>>) =
            entries.partition(|m| m.kind.is_some());
        let notes = skipped.iter().map(|m| Unresolved {
            symbol: m.uid.map(String::from),
            reason: "DocFX HTML section not read, member skipped".into(),
        });
        let symbols = known.into_iter().filter_map(|m| {
            let uid = m
                .uid
                .map_or_else(|| format!("{}.{}", page.uid(), m.decl), String::from);
            let name = Self::member_name(&uid, page.uid());
            let generated = name.contains(['<', '$']) || name == ".cctor";
            (!generated).then(|| self.member(page, m, &uid, &name))
        });
        (symbols.collect(), notes.collect())
    }

    /// A member's name: its uid after the owner's, without parameters or arity, with
    /// constructors named `.ctor`.
    fn member_name(uid: &str, owner: &str) -> String {
        let rest = uid.strip_prefix(owner).and_then(|r| r.strip_prefix('.'));
        let head = rest.unwrap_or(uid).split('(').next().unwrap_or("");
        match head {
            "#ctor" => ".ctor".into(),
            _ => head.split('`').next().unwrap_or(head).into(),
        }
    }

    /// The symbol of one member: its kind, effective visibility, signature or type, value and
    /// ext entries, under the id `Owner#Name`, with the generic arity, the parameter ids of a
    /// callable and the return type of a conversion operator. A member without a "View Source"
    /// link, such as an enum case, takes its type's file and no line, so a finding about it is
    /// placed at the type's line as an enclosing location.
    fn member(&self, page: &'a TypePage, m: Entry<'_>, uid: &str, name: &str) -> Symbol {
        let section = m.kind.unwrap_or("");
        let decl = Decl::new(m.decl);
        let attrs = decl.attributes();
        let kind = Self::member_kind(page, section, &decl);
        let (access, visibility) = self.member_access(page, &decl);
        let context = attrs.context().or_else(|| self.context(page));
        let shown = Self::shown(page, m.tparams);
        let names: Vec<&str> = m.tparams.iter().map(String::as_str).collect();
        let scope = self.scope(page).with_method_params(&names);
        let property = section == "property";
        let callable = matches!(kind, Kind::Constructor | Kind::Method)
            || (property && decl.rest.contains("this["));
        let args = callable.then(|| self.args(page, uid, &decl, (&shown, &scope), context));
        let args = args.unwrap_or_default();
        let ret = decl.returns(section).filter(|t| t != "void");
        let ret = ret.map(|t| (Types::uid(&t, page.links(), &shown), t));
        let reference = |(uid, t): &(String, String)| self.types.reference(uid, t, &scope, context);
        let returns = ret.as_ref().map(reference);
        let conversion = ret
            .as_ref()
            .filter(|_| name == "op_Implicit" || name == "op_Explicit");
        let arity = (!names.is_empty()).then(|| format!("``{}", names.len()));
        let ids: Vec<&str> = args.iter().map(|a| a.id.as_str()).collect();
        let list = callable.then(|| format!("({})", ids.join(",")));
        let to = conversion.map(|(uid, _)| format!("->{}", Types::clr(uid, &scope)));
        let tail: String = [arity, list, to].into_iter().flatten().collect();
        let id = format!("{}#{name}{tail}", page.uid());
        let ins = args.iter().filter(|a| a.modifier.as_deref() == Some("in"));
        let ins: Vec<&str> = ins.map(|a| a.param.name.as_str()).collect();
        let void = ret.as_ref().is_some_and(|(uid, _)| uid == "System.Void");
        let (getter, setter, init) = decl.accessors(&access);
        let generated = attrs.has("CompilerGeneratedAttribute");
        let nullable = returns.as_ref().map(|r| json!(r.nullable));
        let ext = Ext::new()
            .flag("extension", callable && Self::extension(&decl))
            .flag("operator", section == "operator")
            .when(access != "public", "accessibility", json!(access))
            .flag("default_visibility", decl.access.is_none())
            .text("kind", section)
            .text("id", uid)
            .text("visibility", access)
            .flag("compiler_generated", generated)
            .flag("async", decl.has("async"))
            .opt_value("returnNullable", nullable)
            .when(!args.is_empty(), "parameters", Self::parameters(&args))
            .when(!ins.is_empty(), "in_params", json!(ins))
            .when(property, "getter", json!(getter))
            .when(property, "setter", json!(setter))
            .flag("init_only", property && init)
            .flag("value_unrendered", kind == Kind::EnumCase)
            .text("source", "html");
        let shown_returns = returns.clone().filter(|_| !void || kind == Kind::Property);
        let signature = callable.then(|| Signature {
            params: args.into_iter().map(|a| a.param).collect(),
            returns: shown_returns,
            throws: vec![],
        });
        let typed = !matches!(kind, Kind::Constructor | Kind::Method | Kind::EnumCase);
        let valued = matches!(kind, Kind::Constant | Kind::EnumCase);
        let modifiers = decl.modifiers.iter().filter(|w| *w != "async");
        ext.apply(Symbol {
            parent: Some(page.uid().to_string()),
            visibility,
            modifiers: modifiers.cloned().collect(),
            type_params: self.type_params(m.tparams, &decl, &scope),
            signature,
            ty: returns.filter(|_| typed),
            value: decl.value().filter(|_| valued),
            deprecated: attrs.deprecation(),
            internal: attrs.hidden(),
            docs: m.docs.map(String::from),
            annotations: attrs.annotations(),
            location: m.location().or_else(|| {
                let file = page.location()?;
                Some(Location { line: None, ..file })
            }),
            ..Symbol::new(id, kind, name)
        })
    }

    /// The kind of a member from its section, its page and its declaration.
    fn member_kind(page: &TypePage, section: &str, decl: &Decl<'_>) -> Kind {
        match section {
            "constructor" => Kind::Constructor,
            "method" | "operator" => Kind::Method,
            "property" => Kind::Property,
            "field" if page.kind() == "enum" => Kind::EnumCase,
            "field" if decl.has("const") => Kind::Constant,
            "field" => Kind::Field,
            _ => Kind::Event,
        }
    }

    /// The access word of a member, written or implied by its page, and the visibility a caller
    /// outside the assembly gets from it.
    fn member_access(&self, page: &TypePage, decl: &Decl<'_>) -> (String, Visibility) {
        let default = match page.kind() {
            "enum" | "interface" => "public",
            _ => "private",
        };
        let access = decl.access.clone().unwrap_or_else(|| default.into());
        let narrowed = Self::narrower(Self::visibility_of(&access), self.visibility(page));
        let owner = Decl::new(page.decl());
        let sealed = owner.has("sealed") || owner.has("static") || page.kind() == "struct";
        let visibility = match narrowed {
            Visibility::Protected if sealed => Visibility::Internal,
            other => other,
        };
        (access, visibility)
    }

    /// True when the first parameter's first keyword is `this`, which makes an extension method.
    fn extension(decl: &Decl<'_>) -> bool {
        let first = decl.params().into_iter().next();
        first.is_some_and(|p| p.parts().0.as_deref() == Some("this"))
    }

    /// The `parameters` ext entry: each parameter's name, keyword, receiver flag and nullability.
    fn parameters(args: &[Arg]) -> Value {
        let each = args.iter().map(|a| {
            let (name, nullable) = (&a.param.name, a.param.ty.as_ref().and_then(|t| t.nullable));
            json!({"name": name, "modifier": a.modifier, "this": a.this, "nullable": nullable})
        });
        Value::Array(each.collect())
    }

    /// The parameters of a callable declaration. Each type's uid comes from the member's uid when
    /// it lists as many parameters, else from the type shown, resolved with `shown`; the type
    /// reference reads it with `scope`, the parameters in reach.
    fn args(
        &self,
        page: &TypePage,
        uid: &str,
        decl: &Decl<'_>,
        (shown, scope): (&Scope, &Scope),
        context: Option<u8>,
    ) -> Vec<Arg> {
        let items: Vec<CParam> = decl.params();
        let list = uid
            .find('(')
            .zip(uid.rfind(')'))
            .filter(|(open, close)| close > open);
        let listed = list.map(|(open, close)| Decl::split(&uid[open + 1..close]));
        let listed = listed.filter(|uids| uids.len() == items.len());
        items
            .iter()
            .enumerate()
            .map(|(at, item)| {
                let (_, ty, name) = item.parts();
                let uid = listed
                    .as_ref()
                    .map_or_else(|| Types::uid(&ty, page.links(), shown), |u| u[at].clone());
                let modifier = item.modifier();
                let clr = Types::clr(&uid, scope);
                let (kind, id) = match modifier.as_deref() {
                    Some(word @ ("ref" | "in")) => (ParamKind::ByRef, format!("{word} {clr}")),
                    Some("out") => (ParamKind::Out, format!("out {clr}")),
                    Some("params") => (ParamKind::Variadic, clr),
                    _ => (ParamKind::Positional, clr),
                };
                let default = item.default();
                Arg {
                    param: Param {
                        name,
                        kind,
                        ty: Some(self.types.reference(&uid, &ty, scope, context)),
                        optional: default.is_some(),
                        default,
                    },
                    id,
                    modifier,
                    this: item.this(),
                }
            })
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
