# Dart: machine-readable public API

Sample repo: testcontainers-dart, `packages/testcontainers_core` (1 public library, 14 `export` lines, 53 classes, 1 enum, 2 typedefs, 19 functions).

## Verdict
`dart doc` JSON is NOT sufficient (flat search index, no signatures). Use an analyzer-based emitter: `languages/dart/code/extractor/bin/extract.dart` (~190 lines, verified running). It resolves the package entry library and dumps its export namespace (what a consumer can actually import) as JSON. Rich: signatures, params, defaults, bounds, nullability, annotations, docs. Gaps below are small.

## Tools / versions / devbox
- Dart SDK 3.13.0 (devbox `dart@latest`; the sample repo pins `dart@3.7.2`, so the extractor needs `sdk >=3.4`; analyzer 14.7.0 resolved with SDK 3.13, an older SDK will pull an older analyzer whose element API differs: pin per SDK).
- devbox.json: `{"packages":["dart@latest"],"env":{"PUB_CACHE":"$PWD/.pub-cache"}}` (copy in languages/dart/code/extractor/devbox.json).
- Extractor dependency: `analyzer: any` (14.7.0). No other deps.

## Commands (reproducible)
```
# once, inside the target package (needs resolved deps for imports to type)
devbox run -- bash -c 'cd <pkg> && dart pub get'
# extractor deps
devbox run -- bash -c 'cd languages/dart/code/extractor && dart pub get'
# emit
devbox run -- bash -c 'cd languages/dart/code/extractor && dart run bin/extract.dart <abs-or-rel pkg dir> [lib/entry.dart] > api.json'
```
Input: package dir with pubspec.yaml (name read from it) after `pub get`; default entry `lib/<name>.dart`, a second arg selects another public library (multi-library packages need one run per entry or a loop; not built). Output: stdout, one JSON doc (full size 323 KB for testcontainers_core, 14 s incl. startup).

Rejected/evaluated:
- `dart doc --output <dir> .` works (Dart 3.13, 9.7 s): writes `index.json` (213 KB) + `categories.json` + HTML. `index.json` is a flat search index: entries `{name, qualifiedName, href, kind(int), packageRank, desc, enclosedBy}`. No types, params, defaults, annotations, nullability, modifiers. `dart doc` has no `--format`/`--json` option (only `--output`, `--validate-links`, `--dry-run`). Usable only for a name/kind inventory.
- `dartdoc` standalone has no JSON model output either (not run; docs only show HTML/index.json generators).
- `pana` and `dart_api_diff`-style tools: not run (time-boxed; pana needs network/pub.dev scoring and does not emit a public-API model; it is a scorer). Unverified.

## Output format (top level)
`{package, entry, exports[{uri,show[],hide[]}], classes[], mixins[], enums[], extensions[], extensionTypes[], typedefs[], functions[], variables[], getters[], setters[]}`.
Every declaration has `declaredIn` (defining library URI), `exportedAs`, `name`, optional `doc` (raw `///` text), `annotations` (source text without `@`), `deprecated`.
- class: `kind`, `typeParameters[{name,bound}]`, `abstract/sealed/base/final/interface/mixinClass`, `extends`, `implements[]`, `mixins[]`, `constructors[]`, `methods[]`, `getters[]`, `setters[]`, `fields[]`.
- constructor: executable fields + `ctorKind` generative|factory, `const`, `default`, `redirectsTo`.
- executable: `returnType`, `typeParameters`, `parameters[{name,type,kind,nullable,default,initializingFormal,superFormal,covariant}]`, `static/abstract/external/async/generator`. `kind` is requiredPositional|optionalPositional|requiredNamed|optionalNamed.
- field: `type,nullable,static,final,const,late,initializer`.
- enum: `constants[]` + members; mixin: `on[]`; extension: `extendedType` + members; extension type: `representation`; typedef: `aliasedType` (records appear as `({String a, ...})`).

## Inventory verified
Verified on testcontainers_core: classes, enum, typedefs (incl. record typedefs), functions, getters, ctor kinds (generative 53, factory 32), named/positional/required-named params, defaults (64), `@immutable`, `@override`, `@visibleForTesting` (9), `@protected`, sealed, abstract, static, docs, type params (3).
Verified on a synthetic fixture (languages/dart/fixtures/samples/fixture-features.json, built from a throwaway package): `@Deprecated` (+`deprecated:true`), type-param bounds (`T extends num`), `hide` combinator honoured in export namespace (Hidden excluded, Shown included), mixin with `on`, extension, extension type, enum with methods, generic method bounds, nullable `int?` optional positional with default, initializing formals, `@internal`.

## MISSING / lossy
- Visibility annotations are only listed, not interpreted: `@visibleForTesting`/`@internal`/`@protected` members are public symbols and still emitted; the Rust side must filter or flag them. `@internal` classes exported from the entry are emitted too.
- `export ... show/hide` is applied (names resolved through `exportNamespace`) and the directive list is also emitted, but the `exports[]` uri is the relative string only; transitive re-export chains are flattened.
- Top-level `const`/`final` variables show up under `getters` (the namespace yields the synthetic getter) with no `const`/value; the `variables` array stays empty. Fix by mapping `GetterElement.variable`.
- Top-level setters likewise appear under `setters`; class-level fields appear both in `fields` and as synthetic `getters`/`setters` (duplicates; dedupe by name or skip synthetic accessors).
- Types are display strings (`Future<List<T>>`), not structured; type aliases are not expanded; no resolved source location, no line numbers.
- Doc text is raw with `///` prefixes. Annotation arguments only as source text. Default values as source text.
- Only one library per run; `part`/conditional exports (`if (dart.library.io)`) resolve under the host platform configuration only.
- Private-name filtering only by leading underscore (`isPublic`); `library` privacy is fine.
- Requires `pub get` (resolved package_config) and an analyzer version matching the SDK; the analyzer element API changes between majors (v14 `FormalParameterElement`, fragments) so this script is tied to analyzer >=12-ish.
- Sample trimmed: testcontainers_core.api.json is truncated to fit 300 KB (a few trailing classes dropped; structure unmodified); dartdoc-index.truncated.json likewise (full 213 KB).
