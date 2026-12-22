//! The one vocabulary every finding of every language uses: a change code, its impact, the fields
//! that describe the change and the sentence built from them. Reporters and outside tools read
//! these fields, so nothing has to parse a message.

use super::render::render;

/// Who a change hurts first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Impact {
    /// Code that uses the symbol.
    Callers,
    /// Code that implements or extends the symbol.
    Implementers,
    /// Code that still compiles and behaves differently.
    Behavior,
}

impl Impact {
    /// The word a report prints for the impact.
    pub fn as_str(self) -> &'static str {
        match self {
            Impact::Callers => "callers",
            Impact::Implementers => "implementers",
            Impact::Behavior => "behavior",
        }
    }
}

/// Declares [`Code`] with each code's word, default impact, sentence and required fields.
macro_rules! codes {
    ($($(#[$doc:meta])* $name:ident: $word:literal, $impact:ident, [$($field:ident),*], $sentence:literal;)+) => {
        /// What happened, as `part.action`. A finding has exactly one code.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Code {
            $($(#[$doc])* $name),+
        }

        impl Code {
            /// Every code.
            pub const ALL: &'static [Code] = &[$(Code::$name),+];

            /// The word a report prints for the code.
            pub fn as_str(self) -> &'static str {
                match self { $(Code::$name => $word),+ }
            }

            /// The impact a finding has unless its rule says otherwise.
            fn default_impact(self) -> Impact {
                match self { $(Code::$name => Impact::$impact),+ }
            }

            /// The fields a finding of this code must fill, besides `kind` and `name`.
            pub fn required(self) -> &'static [&'static str] {
                match self { $(Code::$name => &[$(stringify!($field)),*]),+ }
            }

            /// The sentence template; modifier codes take theirs from [`Facts::sentence`].
            fn template(self) -> &'static str {
                match self { $(Code::$name => $sentence),+ }
            }
        }
    };
}

codes! {
    /// The declaration is gone.
    DeclarationRemoved: "declaration.removed", Callers, [], "The {kind} {name} was removed. Code that uses it fails.";
    /// The declaration has another name.
    DeclarationRenamed: "declaration.renamed", Callers, [before, after], "The {kind} {name} was renamed from {before} to {after}. Code that uses the old name fails.";
    /// A declaration appeared that can break later.
    DeclarationAdded: "declaration.added", Implementers, [], "The {kind} {name} is new and is open to later breaking changes. Review its declaration.";
    /// The declaration is deprecated.
    DeclarationDeprecated: "declaration.deprecated", Callers, [], "The {kind} {name} is now deprecated. Plan to move away from it.";
    /// The declaration is another sort of thing.
    DeclarationKindChanged: "declaration.kind-changed", Callers, [before, after], "{name} changed kind from {before} to {after}. Code that relies on the old kind fails.";
    /// A parameter appeared.
    ParameterAdded: "parameter.added", Callers, [parameter], "The {kind} {name} has a new parameter {parameter}. Calls written for the old signature can fail.";
    /// A variadic parameter appeared at the end, so calls still compile.
    ParameterVariadicAdded: "parameter.variadic-added", Callers, [parameter], "The {kind} {name} has a new variadic parameter {parameter}. Calls written for the old signature still compile, but the {kind} can no longer be assigned to a variable of its old function type.";
    /// A parameter is gone.
    ParameterRemoved: "parameter.removed", Callers, [parameter], "The parameter {parameter} of the {kind} {name} was removed. Calls that pass it fail.";
    /// A parameter has another name.
    ParameterRenamed: "parameter.renamed", Callers, [before, after], "A parameter of the {kind} {name} was renamed from {before} to {after}. Calls that use the old name fail.";
    /// A parameter is at another position.
    ParameterMoved: "parameter.moved", Callers, [parameter, before, after], "The parameter {parameter} of the {kind} {name} moved from position {before} to {after}. Positional calls fail.";
    /// A parameter can no longer be left out.
    ParameterMadeRequired: "parameter.made-required", Callers, [parameter], "The parameter {parameter} of the {kind} {name} is now required. Calls without it fail.";
    /// The type of a function changed in a way that keeps every call compiling.
    FunctionTypeChanged: "function.type-changed", Callers, [before, after], "The {kind} {name} now returns {after}, not {before}. Calls written for the old signature still compile, but the {kind} can no longer be assigned to a variable of its old function type.";
    /// A parameter has another type.
    ParameterTypeChanged: "parameter.type-changed", Callers, [parameter, before, after], "The parameter {parameter} of the {kind} {name} changed from {before} to {after}. Code written for the old type can fail.";
    /// A parameter is passed another way.
    ParameterPassingChanged: "parameter.passing-changed", Callers, [before, after], "The parameter {parameter} of the {kind} {name} is now passed as {after}, not {before}. Calls written for the old form can fail.";
    /// The return type differs.
    ReturnTypeChanged: "return.type-changed", Callers, [before, after], "The {kind} {name} now returns {after}, not {before}. Code that expects {before} fails.";
    /// The result is returned another way.
    ReturnPassingChanged: "return.passing-changed", Callers, [before, after], "The {kind} {name} changed how it returns its result, from {before} to {after}. Code that relies on the old form fails.";
    /// The declared type differs.
    TypeChanged: "type.changed", Callers, [before, after], "The type of the {kind} {name} changed from {before} to {after}. Code that expects {before} fails.";
    /// The type parameters differ.
    TypeGenericsChanged: "type.generics-changed", Callers, [before, after], "The generic parameters of the {kind} {name} changed from {before} to {after}. Code that uses the old form fails.";
    /// A fixed value differs.
    ValueChanged: "value.changed", Behavior, [before, after], "The value of the {kind} {name} changed from {before} to {after}. Programs behave differently.";
    /// A fixed value is gone.
    ValueRemoved: "value.removed", Callers, [before], "The {kind} {name} no longer has the fixed value {before}. Code that needs a constant fails.";
    /// A default differs.
    DefaultChanged: "default.changed", Behavior, [before, after], "The default of {parameter} in the {kind} {name} changed from {before} to {after}. Calls that omit it behave differently.";
    /// Fewer callers can reach the declaration.
    AccessReduced: "access.reduced", Callers, [before, after], "The {kind} {name} changed from {before} to {after}. Some outside code can no longer use it as before.";
    /// A modifier word appeared.
    ModifierAdded: "modifier.added", Callers, [modifier], "";
    /// A modifier word is gone.
    ModifierRemoved: "modifier.removed", Callers, [modifier], "";
    /// A parent type appeared.
    ParentAdded: "parent.added", Implementers, [after], "The {kind} {name} now includes {after}. Review code that extends or implements it.";
    /// A parent type is gone.
    ParentRemoved: "parent.removed", Callers, [before], "The {kind} {name} no longer extends or implements {before}. Code that uses it that way fails.";
    /// The parent types differ.
    ParentChanged: "parent.changed", Callers, [before, after], "The {kind} {name} changed its parent types from {before} to {after}. Code that uses the old parent fails.";
    /// Implementers must add a member.
    MemberRequirementAdded: "member.requirement-added", Implementers, [owner], "{owner} now requires the {kind} {name}. Every implementation must add it.";
    /// A member appeared in a closed set.
    MemberAdded: "member.added", Callers, [owner], "{owner} has a new {kind} {name}. Code that matches or builds every member fails.";
    /// A member is no longer inherited.
    MemberUninherited: "member.uninherited", Callers, [owner], "{owner} no longer inherits the {kind} {name}. Code that uses it through {owner} fails.";
    /// Two members now share a name.
    MemberMadeAmbiguous: "member.made-ambiguous", Callers, [owner], "{owner} now has two members named {name}. Code that uses the name fails.";
    /// The declaration can fail in another way.
    ErrorAdded: "error.added", Callers, [after], "The {kind} {name} can now throw {after}. Callers must handle it.";
    /// The declaration no longer fails in one way.
    ErrorRemoved: "error.removed", Callers, [before], "The {kind} {name} no longer throws {before}. Code that catches it can fail to compile.";
    /// The calling convention differs.
    AbiChanged: "abi.changed", Callers, [before, after], "The calling convention of the {kind} {name} changed from {before} to {after}. Foreign code that calls it fails.";
    /// A dependency's type is part of the public API.
    DependencyExposed: "dependency.exposed", Callers, [after], "The public {kind} {name} now exposes {after} from a dependency. Its changes can break your users.";
    /// An internal type is part of the public API.
    InternalExposed: "internal.exposed", Callers, [after], "The public {kind} {name} exposes the internal type {after}. Users cannot rely on it.";
}

/// The modifier words with their own sentence: whether it was added, the word, the impact and the
/// sentence.
const MODIFIERS: &[(bool, &str, Impact, &str)] = &[
    (
        true,
        "base",
        Impact::Implementers,
        "The {kind} {name} is now base. Code outside its library that implements it fails.",
    ),
    (
        true,
        "interface",
        Impact::Implementers,
        "The {kind} {name} is now interface. Code outside its library that extends it fails.",
    ),
    (
        true,
        "final",
        Impact::Implementers,
        "The {kind} {name} is now final. Code that extends or overrides it fails.",
    ),
    (
        true,
        "sealed",
        Impact::Implementers,
        "The {kind} {name} is now sealed. Outside code can no longer extend or implement it.",
    ),
    (
        false,
        "sealed",
        Impact::Implementers,
        "The {kind} {name} is no longer sealed. Review what outside implementers can now do.",
    ),
    (
        false,
        "virtual",
        Impact::Implementers,
        "The {kind} {name} is no longer virtual. Code that overrides it fails.",
    ),
    (
        true,
        "abstract",
        Impact::Implementers,
        "The {kind} {name} is now abstract. Code that creates or calls it directly fails, and subclasses must implement it.",
    ),
    (
        true,
        "static",
        Impact::Callers,
        "The {kind} {name} is now static. Code that uses it through an instance can fail.",
    ),
    (
        false,
        "static",
        Impact::Callers,
        "The {kind} {name} is no longer static. Code that depends on it being static fails.",
    ),
    (
        true,
        "read-only",
        Impact::Callers,
        "The {kind} {name} is now read-only. Code that writes to it fails.",
    ),
    (
        true,
        "required",
        Impact::Implementers,
        "The {kind} {name} is now required. Code that leaves it out fails.",
    ),
    (
        true,
        "unsafe",
        Impact::Callers,
        "The {kind} {name} is now unsafe. Safe code can no longer call it.",
    ),
    (
        false,
        "unsafe",
        Impact::Callers,
        "The {kind} {name} is no longer unsafe. Existing unsafe blocks around it cause warnings.",
    ),
    (
        true,
        "target-feature",
        Impact::Callers,
        "The {kind} {name} now requires a CPU feature. Calls from code without it fail.",
    ),
    (
        true,
        "must-use",
        Impact::Callers,
        "The {kind} {name} must now have its result used. Callers that ignore it get a warning.",
    ),
    (
        true,
        "non-exhaustive",
        Impact::Callers,
        "The {kind} {name} is now non-exhaustive. Outside matches need a wildcard arm.",
    ),
    (
        false,
        "non-exhaustive",
        Impact::Callers,
        "The {kind} {name} is no longer non-exhaustive. Review matches that use a wildcard arm.",
    ),
    (
        false,
        "transparent",
        Impact::Callers,
        "The {kind} {name} no longer has a transparent layout. Code that relies on the layout fails.",
    ),
    (
        false,
        "dyn-compatible",
        Impact::Callers,
        "The {kind} {name} can no longer be used as a trait object. Code that uses dyn with it fails.",
    ),
    (
        false,
        "comparable",
        Impact::Callers,
        "The {kind} {name} can no longer be compared. Code that compares values fails.",
    ),
];

/// Whether a return type text says the routine returns nothing, spelled `(none)` or `()`.
fn is_nothing(text: &str) -> bool {
    text == "(none)" || text == "()"
}

/// The namespace that the qualified name of an outermost symbol states: the library of a Dart id,
/// otherwise what stands before the last separator of the name without its parameter list.
pub(crate) fn namespace_of(name: &str) -> Option<String> {
    let namespace = if name.starts_with("package:") || name.starts_with("dart:") {
        name.split_once('#').map(|(library, _)| library)
    } else {
        let bare = name.split('(').next().unwrap_or(name);
        ["::", "\\", "."]
            .iter()
            .filter_map(|separator| bare.rfind(separator))
            .max()
            .map(|at| &bare[..at])
    };
    namespace
        .filter(|found| !found.is_empty())
        .map(str::to_string)
}

/// The namespace of a symbol of `language` by its name alone. A TypeScript module is named by the
/// path of its file, which can hold dots (`services/auth.service`), so no part of that name is a
/// namespace and the whole name stays the module.
pub(crate) fn namespace_in(language: &str, name: &str) -> Option<String> {
    if language == "typescript" {
        return None;
    }
    namespace_of(name)
}

/// The structured description of one finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    pub code: Code,
    pub impact: Impact,
    /// The artifact compared: the crate, module, gem or assembly of the snapshot.
    pub package: Option<String>,
    /// The language namespace of the symbol.
    pub namespace: Option<String>,
    /// The class or type that holds the symbol.
    pub owner: Option<String>,
    /// The language's word for the symbol, such as `method` or `trait`.
    pub kind: String,
    /// The name of the thing that changed.
    pub name: String,
    pub parameter: Option<String>,
    pub modifier: Option<String>,
    pub before: Option<String>,
    pub after: Option<String>,
}

/// The word a developer of `language` uses for a symbol the snapshot calls `kind`.
pub fn kind_word(language: &str, kind: &str) -> String {
    match (language, kind) {
        ("java", "enum_case") => "enum constant",
        ("rust", "enum_case") => "variant",
        ("swift" | "php", "enum_case") => "case",
        ("dart", "enum_case") => "enum value",
        (_, "enum_case") => "enum member",
        ("typescript", "other") => "namespace",
        ("dart", "other") => "extension type",
        _ => return kind.replace('_', " "),
    }
    .into()
}

impl Facts {
    /// A finding of `code` about the thing called `name`, with the code's default impact.
    pub fn new(code: Code, kind: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            code,
            impact: code.default_impact(),
            package: None,
            namespace: None,
            owner: None,
            kind: kind.into(),
            name: name.into(),
            parameter: None,
            modifier: None,
            before: None,
            after: None,
        }
    }

    /// The same facts with the modifier word, whose table entry sets the impact.
    pub fn with_modifier(self, word: impl Into<String>) -> Self {
        let word = word.into();
        let impact = self
            .modifier_entry(&word)
            .map_or(self.impact, |(impact, _)| impact);
        let impact = if word == "final" && self.is_storage() {
            Impact::Callers
        } else if word == "unsafe" && self.code == Code::ModifierAdded && self.kind == "trait" {
            Impact::Implementers
        } else {
            impact
        };
        Self {
            modifier: Some(word),
            impact,
            ..self
        }
    }

    /// The impact and sentence the table holds for `word` under this code's direction.
    fn modifier_entry(&self, word: &str) -> Option<(Impact, &'static str)> {
        let added = self.code == Code::ModifierAdded;
        MODIFIERS
            .iter()
            .find(|(a, w, _, _)| *a == added && *w == word)
            .map(|(_, _, impact, sentence)| (*impact, *sentence))
    }

    /// Whether the symbol holds a value that code can write to.
    fn is_storage(&self) -> bool {
        matches!(
            self.kind.as_str(),
            "field" | "property" | "constant" | "variable"
        )
    }

    /// The fields the code needs that are absent or empty, including `kind` and `name`.
    pub fn missing(&self) -> Vec<&'static str> {
        let filled = |value: &Option<String>| value.as_deref().is_some_and(|v| !v.is_empty());
        let mut missing: Vec<&'static str> = self
            .code
            .required()
            .iter()
            .copied()
            .filter(|field| {
                !filled(match *field {
                    "owner" => &self.owner,
                    "parameter" => &self.parameter,
                    "modifier" => &self.modifier,
                    "before" => &self.before,
                    _ => &self.after,
                })
            })
            .collect();
        if self.kind.is_empty() {
            missing.push("kind");
        }
        if self.name.is_empty() {
            missing.push("name");
        }
        missing
    }

    /// The sentence that tells a reader what happened, built from the code and the fields alone.
    pub fn sentence(&self) -> String {
        let template = match self.code {
            Code::ModifierAdded
                if self.modifier.as_deref() == Some("final") && self.is_storage() =>
            {
                "The {kind} {name} is now final. Code that writes to it fails."
            }
            Code::ModifierAdded
                if self.modifier.as_deref() == Some("unsafe") && self.kind == "trait" =>
            {
                "The {kind} {name} is now unsafe. Existing safe implementations of it fail."
            }
            Code::ModifierAdded | Code::ModifierRemoved => {
                let word = self.modifier.as_deref().unwrap_or("");
                match self.modifier_entry(word) {
                    Some((_, sentence)) => sentence,
                    None if self.code == Code::ModifierAdded => {
                        "The {kind} {name} is now {modifier}."
                    }
                    None => "The {kind} {name} is no longer {modifier}.",
                }
            }
            Code::FunctionTypeChanged if self.parameter.is_some() => {
                "The parameter {parameter} of the {kind} {name} changed from {before} to {after}. Calls written for the old signature still compile, but the {kind} can no longer be assigned to a variable of its old function type."
            }
            Code::ParameterAdded if self.impact == Impact::Implementers => {
                "The {kind} {name} has a new parameter {parameter}. Code that implements or overrides it fails."
            }
            Code::ParameterRemoved
                if self.parameter.as_deref().is_some_and(|p| p.contains(", ")) =>
            {
                "The parameters {parameter} of the {kind} {name} were removed. Calls that pass them fail."
            }
            Code::ParentAdded if self.impact == Impact::Callers => {
                "The {kind} {name} now requires {after} of every class that applies it. A class that does not extend or implement {after} fails."
            }
            Code::MemberRequirementAdded if self.impact == Impact::Behavior => {
                "{owner} gained the {kind} {name}, and the page does not show whether it has a body. A class that implements {owner} must add it, and so must a class that extends {owner} when it has no body. Review them."
            }
            Code::ParentRemoved if self.impact == Impact::Implementers => {
                "The {kind} {name} no longer extends or implements {before}. Review code that uses it that way, since it may no longer compile."
            }
            Code::ParentChanged if self.impact == Impact::Implementers => {
                "The {kind} {name} changed its parent types from {before} to {after}. Review code that uses the old parent."
            }
            Code::DefaultChanged if self.parameter.is_none() => {
                "The default of the {kind} {name} changed from {before} to {after}. Code that relies on it behaves differently."
            }
            Code::ParameterPassingChanged if self.parameter.is_none() => {
                "The parameters of the {kind} {name} are now passed as {after}, not {before}. Calls written for the old form can fail."
            }
            Code::ReturnTypeChanged if self.impact == Impact::Behavior => {
                "The {kind} {name} now returns {after}, not {before}. If {after} is a subtype of {before}, only code compiled against the old method fails. Review it."
            }
            Code::ReturnTypeChanged if self.before.as_deref().is_some_and(is_nothing) => {
                "The {kind} {name} now returns {after}, and returned nothing before. Code that calls it can fail."
            }
            Code::ReturnTypeChanged if self.after.as_deref().is_some_and(is_nothing) => {
                "The {kind} {name} no longer returns {before}. Code that uses the result fails."
            }
            code => code.template(),
        };
        let template = match self.kind == self.name {
            true => template.replace("{kind} {name}", "{name}"),
            false => template.to_string(),
        };
        let kind = self.kind.replace('_', " ");
        let text = |value: &Option<String>| value.clone().unwrap_or_default();
        render(
            &template,
            &[
                ("kind", &kind),
                ("name", &self.name),
                ("owner", &text(&self.owner)),
                ("parameter", &text(&self.parameter)),
                ("modifier", &text(&self.modifier)),
                ("before", &text(&self.before)),
                ("after", &text(&self.after)),
            ],
        )
    }

    /// The fields as the flat JSON object every machine-readable output carries.
    pub fn json(&self) -> serde_json::Map<String, serde_json::Value> {
        [
            ("change", Some(self.code.as_str())),
            ("impact", Some(self.impact.as_str())),
            ("package", self.package.as_deref()),
            ("namespace", self.namespace.as_deref()),
            ("owner", self.owner.as_deref()),
            ("kind", Some(self.kind.as_str())),
            ("name", Some(self.name.as_str())),
            ("parameter", self.parameter.as_deref()),
            ("modifier", self.modifier.as_deref()),
            ("before", self.before.as_deref()),
            ("after", self.after.as_deref()),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_string(), value.into()))
        .collect()
    }
}

#[cfg(test)]
#[path = "taxonomy.test.rs"]
mod tests;
