# Breaking-change rule catalogue

Each row is one canonical concept. Each column is a language that the registry (`mod.rs`) runs.
Every cell is one of:

- `implemented: IDS`: the language's rule file has a rule for the concept, under the ids listed.
- `partial: IDS`: the concept is covered for some of the constructs it applies to. The gap is in the note.
- `missing`: the language has the construct and no rule checks it. The cell is a gap to fill in that language's file.
- `N/A: reason`: the language has no such construct, so no rule is needed.

The ids are the ones users already see. None were renamed. Where a concept already had an id in a
language, the cell names that id. The PHP rows reflect the rules added in this change.

Rules whose concept is generic over all symbols (OBJECT_REMOVED) apply to members too. Java opts out of
OBJECT_REMOVED on purpose (see the registry test): its member rules follow inheritance.

| Concept | Dart | .NET | Go | Java | PHP | Python | Ruby | Rust | Swift | TypeScript |
|---|---|---|---|---|---|---|---|---|---|---|
| OBJECT_REMOVED (any symbol, members included) | implemented: OBJECT_REMOVED | implemented: OBJECT_REMOVED, PROTECTED_OBJECT_REMOVED | implemented: OBJECT_REMOVED | N/A: opted out by design; METHOD_REMOVED, FIELD_REMOVED, CONSTRUCTOR_REMOVED, NESTED_TYPE_REMOVED, ENUM_CONSTANT_REMOVED cover members | implemented: OBJECT_REMOVED | implemented: OBJECT_REMOVED | implemented: OBJECT_REMOVED | implemented: OBJECT_REMOVED | implemented: OBJECT_REMOVED | implemented: OBJECT_REMOVED |
| KIND_CHANGED (class, interface, trait, enum, struct) | missing | implemented: KIND_CHANGED | implemented: OBJECT_CHANGED_KIND | implemented: CLASS_TYPE_CHANGED | implemented: CLASS_BECAME_INTERFACE, CLASS_BECAME_TRAIT, INTERFACE_BECAME_CLASS, INTERFACE_BECAME_TRAIT, TRAIT_BECAME_CLASS, TRAIT_BECAME_INTERFACE | implemented: OBJECT_CHANGED_KIND | implemented: TYPE_KIND_CHANGED | missing | implemented: OBJECT_CHANGED_KIND | implemented: OBJECT_CHANGED_KIND |
| BECAME_FINAL (class, method, field, constant) | partial: FIELD_BECAME_FINAL (fields only; class `final` missing) | implemented: SEALED_ADDED (sealed, the .NET form) | N/A: Go has no final | implemented: CLASS_NOW_FINAL, METHOD_NOW_FINAL | implemented: CLASS_BECAME_FINAL, METHOD_BECAME_FINAL, CONSTANT_BECAME_FINAL | N/A: Python has no final keyword | N/A: Ruby has no final | N/A: Rust has no final | missing: Swift `final` on classes and members | N/A: TypeScript has no final |
| BECAME_ABSTRACT (class, method) | implemented: CLASS_BECAME_ABSTRACT | implemented: ABSTRACT_ADDED | N/A: Go has no abstract | implemented: CLASS_NOW_ABSTRACT | implemented: CLASS_BECAME_ABSTRACT, METHOD_BECAME_ABSTRACT | N/A: Python has no abstract keyword (ABC is runtime) | N/A: Ruby has no abstract keyword | N/A: Rust has no abstract | N/A: Swift has no abstract | missing: `abstract class` and abstract members |
| BECAME_STATIC (method, property, field) | implemented: MEMBER_BECAME_STATIC | implemented: STATIC_CHANGED | N/A: Go has no static members | missing | implemented: METHOD_SCOPE_CHANGED, PROPERTY_SCOPE_CHANGED | missing: staticmethod and classmethod | missing: singleton methods | N/A: Rust has no static members (associated functions take no receiver; covered by TYPE_CHANGED none) | missing: static members | missing: static members |
| BECAME_INSTANCE (method, property, field) | implemented: MEMBER_BECAME_INSTANCE | implemented: STATIC_CHANGED | N/A: Go has no static members | missing | implemented: METHOD_SCOPE_CHANGED, PROPERTY_SCOPE_CHANGED | missing | missing | N/A: Rust has no static members | missing | missing |
| BECAME_READONLY (property, field) | implemented: FIELD_BECAME_FINAL (Dart's readonly is final) | missing | N/A: Go has no readonly | missing | implemented: PROPERTY_BECAME_READONLY | N/A: Python has no readonly declaration | implemented: PROPERTY_BECAME_READONLY | N/A: Rust fields are immutable by default; `mut` is a binding detail | missing: `let` and readonly members | implemented: READONLY_ADDED |
| VISIBILITY_NARROWED (any member or type) | missing | implemented: VISIBILITY_NARROWED | N/A: Go narrowing is a removal of the exported name, covered by OBJECT_REMOVED | implemented: MEMBER_LESS_ACCESSIBLE, CLASS_LESS_ACCESSIBLE | implemented: CONSTANT_VISIBILITY_REDUCED, METHOD_VISIBILITY_REDUCED, PROPERTY_VISIBILITY_REDUCED | N/A: Python visibility is a naming convention; removal is OBJECT_REMOVED | implemented: VISIBILITY_NARROWED | missing: `pub` to private (pub(crate) reach kept language-only) | missing: access levels | implemented: OBJECT_VISIBILITY_NARROWED |
| ANCESTOR_REMOVED (superclass, interface, mixin, trait) | implemented: SUPERTYPE_REMOVED | implemented: SUPERTYPES_CHANGED | implemented: INTERFACE_NO_LONGER_IMPLEMENTS | implemented: SUPERTYPE_REMOVED, METHOD_REMOVED_IN_SUPERCLASS | implemented: ANCESTOR_REMOVED | implemented: CLASS_REMOVED_BASE | implemented: SUPERCLASS_CHANGED | missing: supertrait removal | implemented: CONFORMANCE_REMOVED | implemented: CLASS_REMOVED_BASE |
| MEMBER_REMOVED (method, property, field, constructor, enum member) | implemented: OBJECT_REMOVED | implemented: OBJECT_REMOVED, SETTER_REMOVED | implemented: OBJECT_REMOVED | implemented: METHOD_REMOVED, FIELD_REMOVED, CONSTRUCTOR_REMOVED, ENUM_CONSTANT_REMOVED | implemented: OBJECT_REMOVED | implemented: OBJECT_REMOVED | implemented: OBJECT_REMOVED | implemented: OBJECT_REMOVED | implemented: OBJECT_REMOVED | implemented: OBJECT_REMOVED |
| MEMBER_ADDED_TO_IMPLEMENTABLE (interface, protocol, abstract class) | implemented: MEMBER_ADDED_TO_IMPLEMENTABLE | implemented: INTERFACE_MEMBER_ADDED | missing: interface method added | missing | implemented: INTERFACE_METHOD_ADDED | missing: Protocol and ABC members | N/A: Ruby modules are not declared implementables | implemented: TRAIT_METHOD_ADDED | missing: protocol requirement added | missing: interface member added |
| CONSTANT_VALUE_CHANGED | missing | missing | implemented: CONSTANT_VALUE_CHANGED | missing | implemented: CONSTANT_VALUE_CHANGED | N/A: Python has no constant declaration | missing | missing | missing | missing |
| DEFAULT_VALUE_CHANGED (parameter, property) | missing | missing | N/A: Go has no default values | N/A: Java has no default values | implemented: PROPERTY_DEFAULT_CHANGED | implemented: PARAMETER_CHANGED_DEFAULT | missing | N/A: Rust has no default values | missing | missing |
| TYPE_CHANGED (property, field, parameter, return) | implemented: FIELD_CHANGED_TYPE, PARAMETER_CHANGED_TYPE, RETURN_CHANGED_TYPE | implemented: TYPE_CHANGED, PARAMETER_TYPE_CHANGED, RETURN_TYPE_CHANGED | implemented: TYPE_CHANGED, PARAMETER_CHANGED_TYPE, RETURN_CHANGED_TYPE | partial: CLASS_TYPE_CHANGED only; field, parameter and return types missing | implemented: PROPERTY_TYPE_CHANGED, PARAMETER_CHANGED_TYPE, RETURN_CHANGED_TYPE | partial: RETURN_CHANGED_TYPE only; Python has parameter types but no rule | partial: PARAMETER_TYPE_CHANGED; Ruby has no return types | missing | implemented: TYPE_CHANGED, PARAMETER_CHANGED_TYPE, RETURN_CHANGED_TYPE | partial: PARAMETER_CHANGED_TYPE, RETURN_CHANGED_TYPE; property types missing |
| PARAMETER_REMOVED | implemented: PARAMETER_REMOVED | implemented: PARAMETER_REMOVED | missing | missing | implemented: PARAMETER_REMOVED | implemented: PARAMETER_REMOVED | implemented: PARAMETER_REMOVED | missing | missing | implemented: PARAMETER_REMOVED |
| PARAMETER_ADDED_REQUIRED | implemented: PARAMETER_ADDED_REQUIRED | implemented: REQUIRED_PARAMETER_ADDED | missing | missing | implemented: PARAMETER_ADDED_REQUIRED | implemented: PARAMETER_ADDED_REQUIRED | implemented: REQUIRED_PARAMETER_ADDED | missing | missing | implemented: PARAMETER_ADDED_REQUIRED |
| PARAMETER_BECAME_REQUIRED | implemented: PARAMETER_CHANGED_REQUIRED | missing | N/A: Go has no optional parameters | N/A: Java has no optional parameters | implemented: PARAMETER_BECAME_REQUIRED | implemented: PARAMETER_CHANGED_REQUIRED | missing | N/A: Rust has no optional parameters | implemented: PARAMETER_CHANGED_REQUIRED | implemented: PARAMETER_CHANGED_REQUIRED |
| PARAMETER_KIND_CHANGED (positional, keyword, variadic) | implemented: PARAMETER_CHANGED_KIND | missing | N/A: Go has no parameter kinds | N/A: Java has no parameter kinds | missing: no variadic or named-parameter rule in PHP | implemented: PARAMETER_CHANGED_KIND, PARAMETER_MOVED | missing | N/A: Rust has no parameter kinds | missing | missing |
| PARAMETER_BY_REFERENCE_CHANGED | N/A: Dart has no by-reference parameters | missing: ref and out | N/A: Go passes pointers, covered by TYPE_CHANGED | N/A: Java passes by value | implemented: PARAMETER_CHANGED_BY_REFERENCE | N/A: Python passes objects | N/A: Ruby passes objects | N/A: Rust passes by value; references are TYPE_CHANGED | missing: inout | N/A: TypeScript passes by value |
| RETURN_BY_REFERENCE_CHANGED | N/A: Dart has no reference returns | missing: ref returns | N/A: Go returns values | N/A: Java returns values | implemented: RETURN_BY_REFERENCE_CHANGED | N/A: Python returns objects | N/A: Ruby returns objects | N/A: Rust returns values | N/A: Swift returns values | N/A: TypeScript returns values |

## Language-only rules

These ids stay in their language file because no other language has the construct, or because the
concept does not map cleanly.

- Dart: FIELD_BECAME_PROPERTY (field and getter are one Dart concept only).
- .NET: PROTECTED_OBJECT_REMOVED (protected-family removal), VIRTUAL_REMOVED, TYPE_CONSTRAINT_ADDED, TYPE_PARAMETERS_CHANGED, SUPERTYPES_CHANGED (kept with the member rules).
- Go: CONSTANT_VALUE_CHANGED is shared by concept but kept in Go's file; no other Go rules needed.
- Java: CLASS_LESS_ACCESSIBLE, CLASS_TYPE_CHANGED, METHOD_NOW_FINAL, FIELD_REMOVED_IN_SUPERCLASS, METHOD_REMOVED_IN_SUPERCLASS (inheritance-based member rules; Java opts out of OBJECT_REMOVED).
- PHP: PROPERTY_BECAME_INTERNAL, CLASS_BECAME_INTERNAL, FUNCTION_BECAME_INTERNAL (docblock `@internal` has no equivalent in the other languages' IR).
- Python: PARAMETER_MOVED (positional-only marker and position shift are Python's own).
- Ruby: PROPERTY_BECAME_READONLY and VISIBILITY_NARROWED are shared by concept; Ruby's runtime visibility (private/protected at call time) is kept in its file.
- Rust: all ENUM_*, EXHAUSTIVE_*, FUNCTION_*_UNSAFE and ABI rules, COPY_IMPL_ADDED, DERIVE_TRAIT_IMPL_REMOVED, TRAIT_* additions. Rust's pub(crate) reach has no shared form.
- Swift: ENUM_CASE_ADDED (Swift enum case addition is not exhaustive by default), CONFORMANCE_REMOVED (the Swift form of ANCESTOR_REMOVED).
- TypeScript: PROPERTY_OPTIONAL_TO_REQUIRED (optional property is a TypeScript-specific required-ness change).

## Gaps left

The matrix lists every cell that is still `missing` or `partial`. Those cells are the next work and are
not done here. Each one needs a rule in that language's file and a test that fails without it.
