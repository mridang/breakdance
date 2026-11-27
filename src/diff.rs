//! Compares two snapshots by symbol id and classifies each difference.
//!
//! Removed public API and newly required parameters are breaking; changed types are listed
//! for review without judging their direction; everything added is informational.
//!
//! Every finding also carries a short review comment (title, why it matters, code snippet,
//! suggested fix) and, when the snapshot knows it, a source location, so the same findings can
//! be rendered as plain text, as GitHub review comments or as a markdown summary.

use crate::model::{Kind, Location, Param, Signature, Snapshot, Symbol, Visibility};
use dart::{Direction, Hierarchy};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use crate::languages::dart::diff as dart;

const SNIPPET_LINES: usize = 6;
const WIDE: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Breaking,
    Review,
    Info,
}

impl Severity {
    fn label(self) -> &'static str {
        match self {
            Severity::Breaking => "BREAKING",
            Severity::Review => "REVIEW",
            Severity::Info => "INFO",
        }
    }
}

/// Which side of a pull request diff a comment is anchored to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Side {
    #[serde(rename = "LEFT")]
    Left,
    #[serde(rename = "RIGHT")]
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Placement {
    pub location: Location,
    pub side: Side,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Snippet {
    None,
    /// The old declaration.
    Decl(String),
    /// Old and new declaration of something that changed.
    Change {
        old: String,
        new: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub severity: Severity,
    pub headline: String,
    pub detail: Vec<String>,
    /// One plain-English sentence or two naming the symbol.
    pub title: String,
    pub why: String,
    pub fix: Option<String>,
    pub snippet: Snippet,
    /// Markdown fence language.
    pub fence: String,
    pub placement: Option<Placement>,
}

/// One review comment; `path`/`line`/`side` are `None` when it belongs in the PR summary.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Comment {
    pub path: Option<String>,
    pub line: Option<u32>,
    pub side: Option<Side>,
    pub severity: Severity,
    pub body: String,
    /// Where the finding points, kept for the summary when it cannot be placed inline.
    #[serde(skip)]
    pub origin: Option<String>,
}

fn index(s: &Snapshot) -> BTreeMap<&str, &Symbol> {
    s.symbols.iter().map(|x| (x.id.as_str(), x)).collect()
}

fn kind_name(k: Kind) -> String {
    serde_json::to_value(k)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_else(|| format!("{k:?}").to_lowercase())
}

fn keyword(k: Kind) -> String {
    match k {
        Kind::TypeAlias => "type".to_owned(),
        Kind::EnumCase => "case".to_owned(),
        Kind::Method | Kind::Other => String::new(),
        Kind::Property | Kind::Field => String::new(),
        _ => kind_name(k),
    }
}

fn fence_lang(language: &str) -> String {
    match language {
        "typescript" => "ts",
        "javascript" => "js",
        "python" => "py",
        "ruby" => "rb",
        "csharp" | "dotnet" => "cs",
        "rust" => "rs",
        other => other,
    }
    .to_owned()
}

fn vis_name(v: Visibility) -> &'static str {
    match v {
        Visibility::Public => "public",
        Visibility::Protected => "protected",
        Visibility::Internal => "internal",
        Visibility::Private => "private",
        Visibility::Unknown => "unknown",
    }
}

fn parent_text(sym: &Symbol, idx: &BTreeMap<&str, &Symbol>) -> Option<String> {
    let p = sym.parent.as_deref()?;
    Some(match idx.get(p) {
        Some(ps) => format!("{p} ({})", kind_name(ps.kind)),
        None => p.to_owned(),
    })
}

fn describe(sym: &Symbol) -> String {
    format!("{}, {}", kind_name(sym.kind), vis_name(sym.visibility))
}

fn param_text(p: &Param) -> String {
    format!(
        "{}{}: {}",
        p.name,
        if p.optional { "?" } else { "" },
        p.ty.as_ref().map_or("<unknown>", |t| t.text.as_str())
    )
}

fn returns_text(sig: &Signature) -> String {
    sig.returns
        .as_ref()
        .map_or_else(|| "<none>".to_owned(), |t| t.text.clone())
}

fn supertypes_text(s: &Symbol) -> String {
    s.supertypes
        .iter()
        .map(|t| format!("{} {}", t.relation, t.ty.text))
        .collect::<Vec<_>>()
        .join(", ")
}

fn type_params_text(s: &Symbol) -> String {
    s.type_params
        .iter()
        .map(|tp| {
            let bounds = tp
                .bounds
                .iter()
                .map(|b| b.text.as_str())
                .collect::<Vec<_>>()
                .join(" & ");
            if bounds.is_empty() {
                tp.name.clone()
            } else {
                format!("{} extends {bounds}", tp.name)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

// ----- snippets -----

/// Breaks a long `{ a: x; b: y }` object type into one member per line.
fn pretty_type(text: &str) -> String {
    let t = text.trim();
    if t.len() <= WIDE || !t.starts_with('{') || !t.ends_with('}') {
        return t.to_owned();
    }
    let inner = &t[1..t.len() - 1];
    let mut members = Vec::new();
    let (mut depth, mut start) = (0i32, 0usize);
    let mut prev = ' ';
    for (i, c) in inner.char_indices() {
        match c {
            '(' | '{' | '[' | '<' => depth += 1,
            ')' | '}' | ']' => depth -= 1,
            '>' if prev != '=' => depth -= 1,
            ';' if depth == 0 => {
                members.push(inner[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
        prev = c;
    }
    members.push(inner[start..].trim());
    let mut out = String::from("{\n");
    for m in members.iter().filter(|m| !m.is_empty()) {
        let _ = writeln!(out, "  {m};");
    }
    out.push('}');
    out
}

fn truncate_lines(text: &str, max: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() <= max {
        return lines.join("\n");
    }
    let mut v: Vec<&str> = lines[..max - 1].to_vec();
    v.push("...");
    v.join("\n")
}

/// The declaration as source-like text, at most `SNIPPET_LINES` lines.
fn decl_text(s: &Symbol) -> String {
    let kw = keyword(s.kind);
    let tps = if s.type_params.is_empty() {
        String::new()
    } else {
        format!("<{}>", type_params_text(s))
    };
    let head = if kw.is_empty() {
        format!("{}{tps}", s.name)
    } else {
        format!("{kw} {}{tps}", s.name)
    };
    let text = if let Some(sig) = &s.signature {
        let params: Vec<String> = sig.params.iter().map(param_text).collect();
        let ret = sig
            .returns
            .as_ref()
            .map(|r| format!(": {}", r.text))
            .unwrap_or_default();
        let one = format!("{head}({}){ret}", params.join(", "));
        if one.len() <= WIDE || params.is_empty() {
            one
        } else {
            let body: String = params.iter().map(|p| format!("  {p},\n")).collect();
            format!("{head}(\n{body}){ret}")
        }
    } else if let Some(t) = &s.ty {
        format!("{head}: {}", pretty_type(&t.text))
    } else if s.supertypes.is_empty() {
        head
    } else {
        format!("{head} {}", supertypes_text(s))
    };
    truncate_lines(&text, SNIPPET_LINES)
}

fn type_snippet(name: &str, ty: Option<&str>) -> String {
    truncate_lines(
        &format!("{name}: {}", pretty_type(ty.unwrap_or("<none>"))),
        SNIPPET_LINES,
    )
}

// ----- wording -----

struct Ctx<'a> {
    lang: &'a str,
    oi: BTreeMap<&'a str, &'a Symbol>,
    ni: BTreeMap<&'a str, &'a Symbol>,
    /// Class hierarchy of both snapshots, used for Dart subtype decisions.
    hier: Hierarchy<'a>,
}

/// `Parent.name` for members, plain `name` otherwise.
fn display(sym: &Symbol, idx: &BTreeMap<&str, &Symbol>) -> String {
    match sym.parent.as_deref() {
        Some(p) => {
            let pn = idx.get(p).map_or(p, |x| x.name.as_str());
            format!("{pn}.{}", sym.name)
        }
        None => sym.name.clone(),
    }
}

/// True when a top-level symbol is also listed as a member of the snapshot's default export.
fn in_default_export(sym: &Symbol, idx: &BTreeMap<&str, &Symbol>) -> bool {
    if sym.parent.is_some() {
        return false;
    }
    let Some(ty) = idx.get("default").and_then(|d| d.ty.as_ref()) else {
        return false;
    };
    ["{ ", "; ", ", "]
        .iter()
        .any(|p| ty.text.contains(&format!("{p}{}:", sym.name)))
}

fn file_in(loc: &Option<Location>) -> String {
    loc.as_ref()
        .map(|l| format!(" in `{}`", l.file))
        .unwrap_or_default()
}

fn placement(loc: &Option<Location>, side: Side) -> Option<Placement> {
    loc.clone().map(|location| Placement { location, side })
}

impl Ctx<'_> {
    fn change(&self, severity: Severity, headline: String, detail: Vec<String>) -> Change {
        Change {
            severity,
            headline,
            detail,
            title: String::new(),
            why: String::new(),
            fix: None,
            snippet: Snippet::None,
            fence: fence_lang(self.lang),
            placement: None,
        }
    }

    fn typed(&self) -> bool {
        self.lang == "typescript"
    }

    fn removed(&self, o: &Symbol, public: bool, headline: String, detail: Vec<String>) -> Change {
        let name = display(o, &self.oi);
        let from = match o.parent.as_deref() {
            Some(p) => format!(
                " from `{}`{}",
                self.oi.get(p).map_or(p, |x| x.name.as_str()),
                file_in(&o.location)
            ),
            None => o
                .location
                .as_ref()
                .map(|l| format!(" from `{}`", l.file))
                .unwrap_or_default(),
        };
        let mut c = self.change(
            if public {
                Severity::Breaking
            } else {
                Severity::Info
            },
            headline,
            detail,
        );
        c.placement = placement(&o.location, Side::Left);
        c.snippet = Snippet::Decl(decl_text(o));
        if !public {
            c.title = format!("`{name}` was removed{from}. It was not part of the public API.");
            c.why = "Consumers cannot depend on it, so nothing outside the package should break."
                .to_owned();
            return c;
        }
        let consequence = match (o.parent.is_some(), self.typed()) {
            (false, true) => "Anyone who imports it by name will fail to compile.",
            (true, true) => "Code that uses it will fail to compile.",
            _ => "Anyone who uses it will fail to build.",
        };
        c.title = format!("`{name}` was removed{from}. {consequence}");
        let default = in_default_export(o, &self.oi);
        c.why = if default {
            format!(
                "`{name}` is a member of the default export, so code that calls it through the default import breaks as well as code that imports it by name."
            )
        } else if o.parent.is_some() {
            "Removing a public member breaks every consumer that uses it, so it needs a major version."
                .to_owned()
        } else {
            "Removing a public symbol breaks every consumer that uses it, so it needs a major version."
                .to_owned()
        };
        c.fix = Some(if default {
            format!(
                "Keep `{name}` (and its entry in the default export), or release this as a new major version."
            )
        } else {
            format!("Keep `{name}`, or release this as a new major version.")
        });
        c
    }

    fn added(&self, n: &Symbol, headline: String, detail: Vec<String>) -> Change {
        let name = display(n, &self.ni);
        let mut c = self.change(Severity::Info, headline, detail);
        c.placement = placement(&n.location, Side::Right);
        c.title = format!("`{name}` was added{}.", file_in(&n.location));
        c.why = "New API that consumers can start using; once released it has to be maintained."
            .to_owned();
        c.snippet = Snippet::Decl(decl_text(n));
        c
    }

    /// A review finding about something that changed shape on `new`.
    fn modified(
        &self,
        new: &Symbol,
        what: &str,
        headline: String,
        detail: Vec<String>,
        snippet: Snippet,
    ) -> Change {
        let name = display(new, &self.ni);
        let mut c = self.change(Severity::Review, headline, detail);
        c.placement = placement(&new.location, Side::Right);
        c.title = format!("The {what} of `{name}` changed{}.", file_in(&new.location));
        c.why = if in_default_export(new, &self.ni) {
            "It is part of the default export, so consumers who rely on the old shape may stop compiling or misbehave.".to_owned()
        } else {
            "Consumers who rely on the old shape may stop compiling or behave differently; check that the change is intended.".to_owned()
        };
        c.snippet = snippet;
        c
    }
}

/// Diffs the comparable parts of one symbol present in both snapshots.
fn changed(old: &Symbol, new: &Symbol, cx: &Ctx, out: &mut Vec<Change>) {
    let what = format!("{} ({})", new.id, kind_name(new.kind));
    let name = display(new, &cx.ni);
    let parent = parent_text(new, &cx.ni);
    let at = |lines: Vec<String>| -> Vec<String> {
        let mut v = lines;
        if let Some(p) = &parent {
            v.push(format!("parent: {p}"));
        }
        v
    };
    let ot = old.ty.as_ref().map(|t| t.text.as_str());
    let nt = new.ty.as_ref().map(|t| t.text.as_str());
    if cx.lang == "dart" && old.kind != new.kind {
        if let Some(c) = dart_field_became_property(old, new, cx) {
            out.push(c);
        }
    }
    if ot != nt {
        let mut c = cx.modified(
            new,
            "type",
            format!("changed type of {what}"),
            at(vec![
                format!("old: {}", ot.unwrap_or("<none>")),
                format!("new: {}", nt.unwrap_or("<none>")),
            ]),
            Snippet::Change {
                old: type_snippet(&old.name, ot),
                new: type_snippet(&new.name, nt),
            },
        );
        if let (Some(o), Some(n)) = (ot, nt) {
            // A getter or read-only property is only read; a writable slot is read and written.
            grade_dart(cx, new, o, n, is_read_only(new), &mut c);
        }
        out.push(c);
    }
    let decls = || Snippet::Change {
        old: decl_text(old),
        new: decl_text(new),
    };
    let (os, ns) = (supertypes_text(old), supertypes_text(new));
    if os != ns {
        out.push(cx.modified(
            new,
            "supertypes",
            format!("changed supertypes of {what}"),
            at(vec![format!("old: {os}"), format!("new: {ns}")]),
            decls(),
        ));
    }
    let (otp, ntp) = (type_params_text(old), type_params_text(new));
    if otp != ntp {
        out.push(cx.modified(
            new,
            "type parameters",
            format!("changed type parameters of {what}"),
            at(vec![format!("old: {otp}"), format!("new: {ntp}")]),
            decls(),
        ));
    }
    let (Some(osig), Some(nsig)) = (&old.signature, &new.signature) else {
        return;
    };
    if returns_text(osig) != returns_text(nsig) {
        let mut c = cx.modified(
            new,
            "return type",
            format!("changed return type of {what}"),
            at(vec![
                format!("old: {}", returns_text(osig)),
                format!("new: {}", returns_text(nsig)),
            ]),
            decls(),
        );
        grade_dart(
            cx,
            new,
            &returns_text(osig),
            &returns_text(nsig),
            true,
            &mut c,
        );
        out.push(c);
    }
    let old_params: BTreeMap<&str, &Param> =
        osig.params.iter().map(|p| (p.name.as_str(), p)).collect();
    let new_params: BTreeMap<&str, &Param> =
        nsig.params.iter().map(|p| (p.name.as_str(), p)).collect();
    for p in &nsig.params {
        match old_params.get(p.name.as_str()) {
            None => {
                let mut c = cx.modified(
                    new,
                    "signature",
                    format!(
                        "added {} parameter {} to {what}",
                        if p.optional { "optional" } else { "required" },
                        param_text(p)
                    ),
                    at(vec!["now in: new snapshot".to_owned()]),
                    decls(),
                );
                if p.optional {
                    c.severity = Severity::Info;
                    c.title = format!(
                        "`{name}` gained the optional parameter `{}`{}.",
                        p.name,
                        file_in(&new.location)
                    );
                    c.why = "Existing callers keep working because the parameter is optional."
                        .to_owned();
                } else {
                    c.severity = Severity::Breaking;
                    c.title = format!(
                        "`{name}` now requires the parameter `{}`{}. Existing callers that do not pass it will fail to compile.",
                        param_text(p),
                        file_in(&new.location)
                    );
                    c.why = "A new required parameter breaks every existing call site.".to_owned();
                    c.fix = Some(format!(
                        "Make `{}` optional or give it a default, or release this as a new major version.",
                        p.name
                    ));
                }
                out.push(c);
            }
            Some(o) if param_text(o) != param_text(p) => {
                let mut c = cx.modified(
                    new,
                    "signature",
                    format!("changed parameter {} of {what}", p.name),
                    at(vec![
                        format!("old: {}", param_text(o)),
                        format!("new: {}", param_text(p)),
                    ]),
                    decls(),
                );
                c.title = format!(
                    "The parameter `{}` of `{name}` changed{}.",
                    p.name,
                    file_in(&new.location)
                );
                if let (Some(ot), Some(nt)) = (&o.ty, &p.ty) {
                    grade_dart_param(cx, &ot.text, &nt.text, &mut c);
                }
                out.push(c);
            }
            Some(_) => {}
        }
    }
    for p in &osig.params {
        if !new_params.contains_key(p.name.as_str()) {
            let mut c = cx.modified(
                new,
                "signature",
                format!("removed parameter {} from {what}", param_text(p)),
                at(vec!["was in: old snapshot".to_owned()]),
                decls(),
            );
            c.title = format!(
                "The parameter `{}` was removed from `{name}`{}.",
                p.name,
                file_in(&new.location)
            );
            c.why = "Callers that still pass it will fail to compile or have the argument ignored."
                .to_owned();
            out.push(c);
        }
    }
}

/// A getter or read-only property, or a writable slot that is both read and written.
fn is_read_only(s: &Symbol) -> bool {
    match s.kind {
        Kind::Property => !s.modifiers.iter().any(|m| m == "set"),
        _ => s.modifiers.iter().any(|m| m == "final" || m == "const"),
    }
}

/// Grades a Dart type change. Callers that only read a value accept a narrower type and break on a
/// wider or unrelated one; callers that also write the value break on any change. Records are
/// structural, so any change to a record type breaks. Undecided changes keep their review finding.
fn grade_dart(cx: &Ctx, sym: &Symbol, old: &str, new: &str, read_only: bool, c: &mut Change) {
    if cx.lang != "dart" {
        return;
    }
    let name = display(sym, &cx.ni);
    if dart::is_record(old) || dart::is_record(new) {
        c.severity = Severity::Breaking;
        c.title = format!(
            "The record type of `{name}` changed{}.",
            file_in(&sym.location)
        );
        c.why = "Records are structural: callers that destructure the record or pass it by its old shape stop compiling.".to_owned();
        c.fix = Some("Keep the record shape, or release this as a new major version.".to_owned());
        return;
    }
    // `dynamic` is both top and bottom for assignment: a writable slot's change to or from it is
    // not a breaking change the snapshot can show, so it keeps its review finding.
    if !read_only && (old.contains("dynamic") || new.contains("dynamic")) {
        return;
    }
    let Some(dir) = dart::direction(old, new, &cx.hier) else {
        return;
    };
    match (dir, read_only) {
        (Direction::Narrower, true) => {
            c.severity = Severity::Info;
            c.title = format!("The type of `{name}` narrowed{}.", file_in(&sym.location));
            c.why = "Callers that read the value still receive a value of the old type.".to_owned();
        }
        _ => {
            c.severity = Severity::Breaking;
            c.title = format!(
                "The type of `{name}` changed incompatibly{}.",
                file_in(&sym.location)
            );
            c.why = if read_only {
                "Callers that read the value may receive a type they do not handle.".to_owned()
            } else {
                "Callers that read or assign the value may no longer compile.".to_owned()
            };
            c.fix = Some(format!(
                "Keep the type of `{name}`, or release this as a new major version."
            ));
        }
    }
}

/// A parameter accepts more when its new type is wider; a narrower new type breaks callers.
fn grade_dart_param(cx: &Ctx, old: &str, new: &str, c: &mut Change) {
    if cx.lang != "dart" || old.contains("dynamic") || new.contains("dynamic") {
        return;
    }
    if dart::is_record(old) || dart::is_record(new) {
        c.severity = Severity::Breaking;
        c.why = "Records are structural: callers that pass the old record shape stop compiling."
            .to_owned();
        return;
    }
    match dart::direction(old, new, &cx.hier) {
        Some(Direction::Wider) => {
            c.severity = Severity::Info;
            c.why =
                "Callers that pass the old type still compile, because the new type accepts it."
                    .to_owned();
        }
        Some(_) => {
            c.severity = Severity::Breaking;
            c.why = "Callers that pass a value of the old type may no longer compile.".to_owned();
            c.fix =
                Some("Keep the parameter type, or release this as a new major version.".to_owned());
        }
        None => {}
    }
}

/// A writable Dart field that becomes a getter-only property: writers of the field stop compiling.
fn dart_field_became_property(old: &Symbol, new: &Symbol, cx: &Ctx) -> Option<Change> {
    if !(old.kind == Kind::Field && new.kind == Kind::Property) {
        return None;
    }
    let writable_before = !old.modifiers.iter().any(|m| m == "final" || m == "const");
    if !writable_before || new.modifiers.iter().any(|m| m == "set") {
        return None;
    }
    let name = display(new, &cx.ni);
    let mut c = cx.modified(
        new,
        "kind",
        format!("changed {name} from a writable field to a read-only property"),
        vec![
            "was: field".to_owned(),
            "now: read-only property".to_owned(),
        ],
        Snippet::Change {
            old: decl_text(old),
            new: decl_text(new),
        },
    );
    c.severity = Severity::Breaking;
    c.title = format!(
        "`{name}` was a writable field and is now a read-only property{}. Code that assigns to it will fail to compile.",
        file_in(&new.location)
    );
    c.why = "Consumers that assign the member break, so it needs a major version.".to_owned();
    c.fix = Some(format!(
        "Add a setter to `{name}`, or release this as a new major version."
    ));
    Some(c)
}

/// True when a member added to a Dart type is a new obligation for implementers: the type is an
/// abstract class or interface that other code can implement (not final, sealed or base), and the
/// member is public instance API. Concrete classes and static members are not obligations.
fn dart_is_obligation_for_implementers(n: &Symbol, idx: &BTreeMap<&str, &Symbol>) -> bool {
    let Some(parent) = n.parent.as_deref().and_then(|p| idx.get(p)) else {
        return false;
    };
    let abstract_type = parent.kind == Kind::Interface
        || parent
            .modifiers
            .iter()
            .any(|m| m == "abstract" || m == "interface");
    matches!(parent.kind, Kind::Class | Kind::Interface | Kind::Mixin)
        && abstract_type
        && !parent
            .modifiers
            .iter()
            .any(|m| m == "final" || m == "sealed" || m == "base")
        && parent.visibility == Visibility::Public
        && !parent.internal
        && n.visibility == Visibility::Public
        && !n.internal
        && !n.modifiers.iter().any(|m| m == "static" || m == "const")
        && matches!(n.kind, Kind::Method | Kind::Property | Kind::Field)
}

fn dart_added_obligation(n: &Symbol, idx: &BTreeMap<&str, &Symbol>, c: &mut Change) {
    let name = display(n, idx);
    c.severity = Severity::Breaking;
    c.title = format!(
        "`{name}` was added to a type that others can implement{}. Classes that implement it must now provide the member.",
        file_in(&n.location)
    );
    c.why = "Dart implementers must supply every member of the type they implement, so existing implementations stop compiling.".to_owned();
    c.fix = Some(format!(
        "Make the type `final`, `sealed` or `base`, or release this as a new major version."
    ));
}

/// Compares two snapshots; `lang` wording follows the new snapshot.
pub fn diff(old: &Snapshot, new: &Snapshot) -> Vec<Change> {
    let cx = Ctx {
        lang: &new.language,
        oi: index(old),
        ni: index(new),
        hier: Hierarchy::new(&[&old.symbols, &new.symbols]),
    };
    let mut out = Vec::new();
    for (id, o) in &cx.oi {
        match cx.ni.get(id) {
            None => {
                let public = matches!(o.visibility, Visibility::Public | Visibility::Protected)
                    && !o.internal;
                let noun = if o.parent.is_some() {
                    "member"
                } else {
                    "symbol"
                };
                let mut detail = vec!["was in: old snapshot".to_owned()];
                if let Some(p) = parent_text(o, &cx.oi) {
                    detail[0].push_str(&format!("  ·  parent: {p}"));
                }
                out.push(cx.removed(
                    o,
                    public,
                    format!("removed {noun} {id} ({})", describe(o)),
                    detail,
                ));
            }
            Some(n) => changed(o, n, &cx, &mut out),
        }
    }
    for (id, n) in &cx.ni {
        if !cx.oi.contains_key(id) {
            let noun = if n.parent.is_some() {
                "member"
            } else {
                "symbol"
            };
            let mut detail = vec!["now in: new snapshot".to_owned()];
            if let Some(p) = parent_text(n, &cx.ni) {
                detail[0].push_str(&format!("  ·  parent: {p}"));
            }
            let mut c = cx.added(n, format!("added {noun} {id} ({})", describe(n)), detail);
            if cx.lang == "dart" && dart_is_obligation_for_implementers(n, &cx.ni) {
                dart_added_obligation(n, &cx.ni, &mut c);
            }
            out.push(c);
        }
    }
    out.sort_by_key(|c| c.severity);
    out
}

pub fn text(changes: &[Change]) -> String {
    let mut s = String::new();
    let pad = " ".repeat(10);
    for c in changes {
        let _ = writeln!(s, "{:<10}{}", c.severity.label(), c.headline);
        for d in &c.detail {
            let _ = writeln!(s, "{pad}{d}");
        }
    }
    let n = |sev| changes.iter().filter(|c| c.severity == sev).count();
    let _ = writeln!(
        s,
        "{} breaking, {} review, {} info",
        n(Severity::Breaking),
        n(Severity::Review),
        n(Severity::Info)
    );
    s
}

pub fn has_breaking(changes: &[Change]) -> bool {
    changes.iter().any(|c| c.severity == Severity::Breaking)
}

// ----- comments -----

fn fenced(fence: &str, code: &str) -> String {
    format!("```{fence}\n{code}\n```")
}

fn body(c: &Change) -> String {
    let mut b = c.title.clone();
    let _ = write!(b, "\n\n**Why it matters:** {}", c.why);
    match &c.snippet {
        Snippet::None => {}
        Snippet::Decl(d) => {
            let _ = write!(b, "\n\n{}", fenced(&c.fence, d));
        }
        Snippet::Change { old, new } => {
            let _ = write!(
                b,
                "\n\nBefore:\n\n{}\n\nAfter:\n\n{}",
                fenced(&c.fence, old),
                fenced(&c.fence, new)
            );
        }
    }
    if let Some(f) = &c.fix {
        let _ = write!(b, "\n\n**Suggested fix:** {f}");
    }
    b
}

/// One review comment per finding. Removed symbols point at the old file (LEFT), everything
/// else at the new file (RIGHT); findings without a location carry no path or line.
pub fn comments(changes: &[Change]) -> Vec<Comment> {
    changes
        .iter()
        .map(|c| {
            let (path, line, side, origin) = match &c.placement {
                Some(p) => (
                    Some(p.location.file.clone()),
                    Some(p.location.line),
                    Some(p.side),
                    Some(format!(
                        "`{}:{}` ({})",
                        p.location.file,
                        p.location.line,
                        match p.side {
                            Side::Left => "before this change",
                            Side::Right => "after this change",
                        }
                    )),
                ),
                None => (None, None, None, None),
            };
            Comment {
                path,
                line,
                side,
                severity: c.severity,
                body: body(c),
                origin,
            }
        })
        .collect()
}

pub fn github_json(comments: &[Comment]) -> String {
    let mut s = serde_json::to_string_pretty(comments).unwrap_or_else(|_| "[]".to_owned());
    s.push('\n');
    s
}

// ----- pull request placement -----

/// What a unified diff touches: every file, and the added lines of the new side.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PrDiff {
    pub files: BTreeSet<String>,
    pub added: BTreeMap<String, BTreeSet<u32>>,
}

impl PrDiff {
    pub fn parse(text: &str) -> PrDiff {
        let mut d = PrDiff::default();
        let mut cur: Option<String> = None;
        let mut next: u32 = 0;
        let mut in_hunk = false;
        let strip = |p: &str| -> Option<String> {
            let p = p.split('\t').next().unwrap_or(p).trim();
            if p == "/dev/null" {
                return None;
            }
            Some(
                p.strip_prefix("a/")
                    .or_else(|| p.strip_prefix("b/"))
                    .unwrap_or(p)
                    .to_owned(),
            )
        };
        for line in text.lines() {
            if line.starts_with("diff --git ") {
                in_hunk = false;
                cur = None;
            } else if !in_hunk && line.starts_with("--- ") {
                if let Some(p) = strip(&line[4..]) {
                    d.files.insert(p);
                }
            } else if !in_hunk && line.starts_with("+++ ") {
                cur = strip(&line[4..]);
                if let Some(p) = &cur {
                    d.files.insert(p.clone());
                }
            } else if line.starts_with("@@") {
                in_hunk = true;
                next = line
                    .split_whitespace()
                    .find(|t| t.starts_with('+'))
                    .and_then(|t| t[1..].split(',').next())
                    .and_then(|n| n.parse().ok())
                    .unwrap_or(0);
            } else if in_hunk {
                match line.chars().next() {
                    Some('+') => {
                        if let Some(f) = &cur {
                            d.added.entry(f.clone()).or_default().insert(next);
                        }
                        next += 1;
                    }
                    Some('-') | Some('\\') => {}
                    _ => next += 1,
                }
            }
        }
        d
    }
}

/// Keeps a comment inline only when the PR diff shows its line (RIGHT: an added line; LEFT: the
/// file is in the diff). Every other comment moves to the summary with its location in the body.
pub fn place_in_pr(comments: Vec<Comment>, pr: &PrDiff) -> Vec<Comment> {
    comments
        .into_iter()
        .map(|mut c| {
            let (Some(path), Some(line), Some(side)) = (&c.path, c.line, c.side) else {
                return c;
            };
            let keep = match side {
                Side::Right => pr.added.get(path).is_some_and(|l| l.contains(&line)),
                Side::Left => pr.files.contains(path),
            };
            if !keep {
                if let Some(o) = &c.origin {
                    let _ = write!(c.body, "\n\n_Location: {o}._");
                }
                c.path = None;
                c.line = None;
                c.side = None;
            }
            c
        })
        .collect()
}

/// Markdown for a PR comment: BREAKING / REVIEW / INFO headings with one bullet per finding.
/// Pass the comments that still need a home (all of them, or only those moved by `place_in_pr`).
pub fn markdown_summary(comments: &[Comment]) -> String {
    let mut s = String::from("## API changes\n");
    if comments.is_empty() {
        s.push_str("\nNo API changes to report.\n");
        return s;
    }
    for sev in [Severity::Breaking, Severity::Review, Severity::Info] {
        let group: Vec<&Comment> = comments.iter().filter(|c| c.severity == sev).collect();
        if group.is_empty() {
            continue;
        }
        let _ = write!(s, "\n### {} ({})\n", sev.label(), group.len());
        for c in group {
            let body = match &c.origin {
                Some(o) if !c.body.contains("_Location:") => {
                    format!("{}\n\n_Location: {o}._", c.body)
                }
                _ => c.body.clone(),
            };
            s.push('\n');
            for (i, line) in body.lines().enumerate() {
                let _ = match (i, line.is_empty()) {
                    (0, _) => writeln!(s, "- {line}"),
                    (_, true) => writeln!(s),
                    _ => writeln!(s, "  {line}"),
                };
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ParamKind, SCHEMA_VERSION, SourceInfo, TypeRef};

    fn snap(symbols: Vec<Symbol>) -> Snapshot {
        Snapshot {
            schema_version: SCHEMA_VERSION,
            language: "typescript".into(),
            package: "pkg".into(),
            source: SourceInfo {
                tool: "t".into(),
                tool_version: None,
                format_version: None,
            },
            symbols,
            unresolved: vec![],
        }
    }

    fn sym(id: &str, kind: Kind, parent: Option<&str>, vis: Visibility) -> Symbol {
        let mut s = Symbol::new(id, kind, id.rsplit('.').next().unwrap());
        s.parent = parent.map(str::to_owned);
        s.visibility = vis;
        s
    }

    fn param(name: &str, ty: &str, optional: bool) -> Param {
        Param {
            name: name.into(),
            kind: ParamKind::Positional,
            ty: Some(TypeRef::text(ty)),
            optional,
            default: None,
        }
    }

    fn func(params: Vec<Param>) -> Symbol {
        let mut s = sym("run", Kind::Function, None, Visibility::Public);
        s.signature = Some(Signature {
            params,
            returns: Some(TypeRef::text("void")),
            throws: vec![],
        });
        s
    }

    fn only(changes: &[Change]) -> &Change {
        assert_eq!(changes.len(), 1, "{changes:?}");
        &changes[0]
    }

    #[test]
    fn removed_public_member_is_breaking() {
        let iface = sym("Cfg", Kind::Interface, None, Visibility::Public);
        let user = sym(
            "Cfg.username",
            Kind::Property,
            Some("Cfg"),
            Visibility::Public,
        );
        let old = snap(vec![iface.clone(), user]);
        let new = snap(vec![iface]);
        let out = diff(&old, &new);
        let c = only(&out);
        assert_eq!(c.severity, Severity::Breaking);
        assert_eq!(c.headline, "removed member Cfg.username (property, public)");
        assert_eq!(
            c.detail[0],
            "was in: old snapshot  ·  parent: Cfg (interface)"
        );
        assert!(has_breaking(&out));
        assert!(text(&out).ends_with("1 breaking, 0 review, 0 info\n"));
    }

    #[test]
    fn removed_internal_symbol_is_not_breaking() {
        let mut hidden = sym("Cfg.secret", Kind::Property, None, Visibility::Public);
        hidden.internal = true;
        let private = sym("Cfg.p", Kind::Property, None, Visibility::Private);
        let out = diff(&snap(vec![hidden, private]), &snap(vec![]));
        assert!(!has_breaking(&out));
        assert_eq!(out.len(), 2);
    }

    #[test]
    fn added_optional_param_is_info() {
        let old = snap(vec![func(vec![param("a", "string", false)])]);
        let new = snap(vec![func(vec![
            param("a", "string", false),
            param("b", "number", true),
        ])]);
        let out = diff(&old, &new);
        assert_eq!(only(&out).severity, Severity::Info);
        assert!(!has_breaking(&out));
    }

    #[test]
    fn added_required_param_is_breaking() {
        let old = snap(vec![func(vec![param("a", "string", false)])]);
        let new = snap(vec![func(vec![
            param("a", "string", false),
            param("b", "number", false),
        ])]);
        let out = diff(&old, &new);
        assert_eq!(only(&out).severity, Severity::Breaking);
        assert!(has_breaking(&out));
    }

    #[test]
    fn changed_param_type_is_review() {
        let old = snap(vec![func(vec![param("a", "string", false)])]);
        let new = snap(vec![func(vec![param("a", "number", false)])]);
        let out = diff(&old, &new);
        let c = only(&out);
        assert_eq!(c.severity, Severity::Review);
        assert_eq!(c.detail[0], "old: a: string");
        assert_eq!(c.detail[1], "new: a: number");
        assert!(!has_breaking(&out));
    }

    #[test]
    fn identical_snapshots_report_nothing() {
        let s = snap(vec![func(vec![param("a", "string", false)])]);
        assert!(diff(&s, &s).is_empty());
    }

    fn at(mut s: Symbol, file: &str, line: u32) -> Symbol {
        s.location = Some(Location {
            file: file.into(),
            line,
        });
        s
    }

    fn removed_fn() -> (Snapshot, Snapshot) {
        let mut f = func(vec![
            param("pluginConfig", "PackagistPluginConfig", false),
            param("context", "VerifyReleaseContext", false),
        ]);
        f.name = "publish".into();
        f.id = "publish".into();
        (snap(vec![at(f, "src/index.ts", 204)]), snap(vec![]))
    }

    #[test]
    fn title_names_symbol_and_file_with_fenced_short_snippet() {
        let (old, new) = removed_fn();
        let out = diff(&old, &new);
        let c = only(&out);
        assert!(
            c.title
                .starts_with("`publish` was removed from `src/index.ts`."),
            "{}",
            c.title
        );
        let b = &comments(&out)[0].body;
        assert!(b.contains("**Why it matters:**"));
        assert!(b.contains("**Suggested fix:** Keep `publish`"));
        let code: Vec<&str> = b.split("```").collect();
        assert_eq!(code.len(), 3, "{b}");
        assert!(code[0].ends_with('\n') && code[1].starts_with("ts\n"));
        assert!(code[1].lines().count() - 1 <= 6);
        assert!(code[1].contains("function publish("));
    }

    #[test]
    fn snippet_is_truncated_to_six_lines() {
        let params = (0..12)
            .map(|i| param(&format!("p{i}"), "string", false))
            .collect();
        let d = decl_text(&func(params));
        assert_eq!(d.lines().count(), 6, "{d}");
        assert!(d.ends_with("..."));
    }

    #[test]
    fn changed_type_shows_old_and_new_in_two_fenced_blocks() {
        let mut o = at(
            sym("def", Kind::Variable, None, Visibility::Public),
            "src/i.ts",
            9,
        );
        let mut n = at(o.clone(), "src/i.ts", 7);
        o.ty = Some(TypeRef::text(
            "{ prepare: (a: string) => Promise<void>; publish: (a: string) => Promise<void>; verify: (a: string) => Promise<void> }",
        ));
        n.ty = Some(TypeRef::text(
            "{ prepare: (a: string) => Promise<void>; verify: (a: string) => Promise<void> }",
        ));
        let out = diff(&snap(vec![o]), &snap(vec![n]));
        let b = &comments(&out)[0].body;
        assert!(b.contains("Before:") && b.contains("After:"));
        assert_eq!(b.matches("```ts").count(), 2, "{b}");
        assert!(b.contains("  publish: (a: string) => Promise<void>;"));
        assert!(b.starts_with("The type of `def` changed in `src/i.ts`."));
    }

    #[test]
    fn default_export_member_gets_default_export_reason() {
        let mut d = sym("default", Kind::Variable, None, Visibility::Public);
        d.ty = Some(TypeRef::text("{ publish: () => void }"));
        let (mut old, new) = removed_fn();
        old.symbols.push(d.clone());
        let mut nd = d;
        nd.ty = Some(TypeRef::text("{ }"));
        let new = snap([new.symbols, vec![nd]].concat());
        let out = diff(&old, &new);
        let c = out.iter().find(|c| c.title.contains("`publish`")).unwrap();
        assert!(c.why.contains("default export"), "{}", c.why);
    }

    #[test]
    fn github_json_has_path_line_side_and_null_without_location() {
        let (old, new) = removed_fn();
        let json: serde_json::Value =
            serde_json::from_str(&github_json(&comments(&diff(&old, &new)))).unwrap();
        assert_eq!(json[0]["path"], "src/index.ts");
        assert_eq!(json[0]["line"], 204);
        assert_eq!(json[0]["side"], "LEFT");
        assert_eq!(json[0]["severity"], "breaking");
        let bare = snap(vec![func(vec![param("a", "string", false)])]);
        let added = snap(vec![]);
        let json: serde_json::Value =
            serde_json::from_str(&github_json(&comments(&diff(&bare, &added)))).unwrap();
        assert!(json[0]["path"].is_null() && json[0]["line"].is_null());
        assert!(json[0]["body"].as_str().unwrap().contains("`run`"));
    }

    #[test]
    fn added_symbol_uses_new_location_on_the_right() {
        let f = at(func(vec![]), "src/a.ts", 12);
        let c = comments(&diff(&snap(vec![]), &snap(vec![f])));
        assert_eq!((c[0].line, c[0].side), (Some(12), Some(Side::Right)));
    }

    const PR: &str = "diff --git a/src/index.ts b/src/index.ts\n--- a/src/index.ts\n+++ b/src/index.ts\n@@ -147,3 +147,6 @@ x\n ctx\n+added a\n+added b\n-gone\n+added c\n ctx\n";

    #[test]
    fn pr_diff_parser_collects_added_right_lines() {
        let d = PrDiff::parse(PR);
        assert!(d.files.contains("src/index.ts"));
        let lines: Vec<u32> = d.added["src/index.ts"].iter().copied().collect();
        assert_eq!(lines, vec![148, 149, 150]);
    }

    #[test]
    fn pr_filter_moves_out_of_diff_lines_to_summary() {
        let mk = |file: &str, line: u32, side: Side| Comment {
            path: Some(file.into()),
            line: Some(line),
            side: Some(side),
            severity: Severity::Review,
            body: "b".into(),
            origin: Some(format!("`{file}:{line}`")),
        };
        let pr = PrDiff::parse(PR);
        let out = place_in_pr(
            vec![
                mk("src/index.ts", 149, Side::Right),
                mk("src/index.ts", 300, Side::Right),
                mk("src/index.ts", 300, Side::Left),
                mk("src/other.ts", 3, Side::Left),
            ],
            &pr,
        );
        assert_eq!(out[0].path.as_deref(), Some("src/index.ts"));
        assert!(out[1].path.is_none() && out[1].line.is_none());
        assert!(out[1].body.contains("`src/index.ts:300`"));
        assert_eq!(out[2].side, Some(Side::Left));
        assert!(out[3].path.is_none());
    }

    #[test]
    fn markdown_summary_groups_by_severity() {
        let (old, new) = removed_fn();
        let md = markdown_summary(&comments(&diff(&old, &new)));
        assert!(md.contains("### BREAKING (1)"));
        assert!(md.contains("- `publish` was removed"));
        assert!(md.contains("  ```ts"));
        assert!(md.contains("_Location: `src/index.ts:204`"));
        assert!(markdown_summary(&[]).contains("No API changes"));
    }

    fn dart_snap(symbols: Vec<Symbol>) -> Snapshot {
        let mut s = snap(symbols);
        s.language = "dart".into();
        s
    }

    fn class_with(id: &str, mods: &[&str]) -> Symbol {
        let mut s = sym(id, Kind::Class, None, Visibility::Public);
        s.modifiers = mods.iter().map(|m| (*m).to_owned()).collect();
        s
    }

    fn member(id: &str, parent: &str, kind: Kind, ty: &str, mods: &[&str]) -> Symbol {
        let mut s = sym(id, kind, Some(parent), Visibility::Public);
        s.ty = Some(TypeRef::text(ty));
        s.modifiers = mods.iter().map(|m| (*m).to_owned()).collect();
        s
    }

    fn method(id: &str, parent: &str, ret: &str) -> Symbol {
        let mut s = sym(id, Kind::Method, Some(parent), Visibility::Public);
        s.signature = Some(Signature {
            params: vec![],
            returns: Some(TypeRef::text(ret)),
            throws: vec![],
        });
        s
    }

    fn with_params(mut s: Symbol, params: Vec<Param>) -> Symbol {
        let returns = s.signature.as_ref().and_then(|g| g.returns.clone());
        s.signature = Some(Signature {
            params,
            returns,
            throws: vec![],
        });
        s
    }

    fn dart_breaking(old: Vec<Symbol>, new: Vec<Symbol>) -> bool {
        has_breaking(&diff(&dart_snap(old), &dart_snap(new)))
    }

    fn dart_base() -> Symbol {
        class_with("C", &[])
    }

    #[test]
    fn dart_field_that_becomes_getter_only_is_breaking() {
        let old = vec![dart_base(), member("C.v", "C", Kind::Field, "String", &[])];
        let new = vec![
            dart_base(),
            member("C.v", "C", Kind::Property, "String", &["get"]),
        ];
        let changes = diff(&dart_snap(old), &dart_snap(new));
        assert!(changes.iter().any(|c| c.severity == Severity::Breaking
            && c.title.contains("read-only property")), "{changes:?}");
    }

    #[test]
    fn dart_field_that_gains_a_setter_is_not_breaking() {
        let old = vec![dart_base(), member("C.v", "C", Kind::Field, "String", &[])];
        let new = vec![
            dart_base(),
            member("C.v", "C", Kind::Property, "String", &["get", "set"]),
        ];
        assert!(!dart_breaking(old, new));
    }

    #[test]
    fn dart_return_widening_is_breaking_and_narrowing_is_not() {
        let wide = |r: &str| vec![dart_base(), method("C.n", "C", r)];
        assert!(dart_breaking(wide("int"), wide("num")));
        assert!(!dart_breaking(wide("num"), wide("int")));
        assert!(dart_breaking(wide("String"), wide("String?")));
        assert!(!dart_breaking(wide("String?"), wide("String")));
    }

    #[test]
    fn dart_writable_field_change_breaks_both_directions() {
        let field = |t: &str| vec![dart_base(), member("C.v", "C", Kind::Field, t, &[])];
        assert!(dart_breaking(field("String"), field("String?")));
        assert!(dart_breaking(field("String?"), field("String")));
    }

    #[test]
    fn dart_dynamic_on_a_writable_field_is_not_graded_breaking() {
        let field = |t: &str| vec![dart_base(), member("C.v", "C", Kind::Field, t, &[])];
        assert!(!dart_breaking(field("dynamic"), field("Object?")));
    }

    #[test]
    fn dart_record_shape_change_is_breaking() {
        let rec = |t: &str| vec![dart_base(), method("C.r", "C", t)];
        assert!(dart_breaking(
            rec("({int? a, String b})"),
            rec("({int a, String b})")
        ));
    }

    #[test]
    fn dart_parameter_narrowing_is_breaking_and_widening_is_not() {
        let with = |t: &str| {
            vec![
                dart_base(),
                with_params(method("C.m", "C", "void"), vec![param("x", t, false)]),
            ]
        };
        assert!(dart_breaking(with("String?"), with("String")));
        assert!(!dart_breaking(with("String"), with("String?")));
    }

    #[test]
    fn dart_parameter_involving_dynamic_is_not_graded_breaking() {
        let with = |t: &str| {
            vec![
                dart_base(),
                with_params(method("C.m", "C", "void"), vec![param("x", t, false)]),
            ]
        };
        assert!(!dart_breaking(with("dynamic"), with("Object?")));
    }

    #[test]
    fn dart_member_added_to_abstract_class_is_breaking() {
        let old = vec![class_with("C", &["abstract"])];
        let mut added = member("C.m", "C", Kind::Method, "", &["abstract"]);
        added.ty = None;
        let new = vec![class_with("C", &["abstract"]), added];
        assert!(dart_breaking(old, new));
    }

    #[test]
    fn dart_member_added_to_concrete_or_final_or_static_is_not_breaking() {
        let plain = |mods: &[&str]| vec![class_with("C", mods)];
        let with_method = |mods: &[&str], kind_mods: &[&str]| {
            let mut v = plain(mods);
            let mut m = method("C.m", "C", "void");
            m.modifiers = kind_mods.iter().map(|x| (*x).to_owned()).collect();
            v.push(m);
            v
        };
        assert!(!dart_breaking(plain(&[]), with_method(&[], &[])));
        assert!(!dart_breaking(
            plain(&["abstract", "final"]),
            with_method(&["abstract", "final"], &[])
        ));
        assert!(!dart_breaking(
            plain(&["abstract"]),
            with_method(&["abstract"], &["static"])
        ));
        let mut k = member("C.k", "C", Kind::Field, "int", &["const", "static"]);
        k.ty = Some(TypeRef::text("int"));
        let added_const = vec![class_with("C", &["abstract"]), k];
        assert!(!dart_breaking(plain(&["abstract"]), added_const));
    }

    #[test]
    fn non_dart_return_widening_keeps_review_grade() {
        let mut old = snap(vec![method("C.n", "C", "int")]);
        let mut new = snap(vec![method("C.n", "C", "num")]);
        old.language = "typescript".into();
        new.language = "typescript".into();
        let changes = diff(&old, &new);
        assert!(!has_breaking(&changes), "{changes:?}");
    }
}
