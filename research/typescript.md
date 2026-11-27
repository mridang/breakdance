# TypeScript public-API JSON: validation

Sample repo: mridang/eslint-defaults (copied to a temp dir, original untouched; temp dir deleted afterwards).
Its real public API is tiny (one default-exported function, typedoc.json = 11KB, full size, untrimmed). To exercise every construct a hand-written probe (`probe-shapes.ts`, `probe-index.ts`) was added in the temp copy; its output is `typedoc-probe-all-constructs.json` (72KB, full). All samples are under 300KB, so nothing was trimmed.

## Tools
- TypeDoc 0.28.20 (TypeScript 5.9.3), JSON `schemaVersion` "2.0" (top-level key). Primary candidate.
- API Extractor 7.60.1 (`.api.json` doc model, `metadata.schemaVersion` 1011). Secondary.
- devbox packages: `nodejs@22`. npm installs project-local (`NPM_CONFIG_PREFIX=$PWD/.devbox/npm`, `npm install --no-save typedoc @microsoft/api-extractor`).

## Commands (run via `devbox run -- ./script.sh`, bash script)
TypeDoc:
`npx typedoc --json out/typedoc.json --entryPoints src/index.ts --tsconfig tsconfig.json --skipErrorChecking --excludeInternal false --excludePrivate false --excludeProtected false --basePath .`
(the flags `--exclude*` false keep @internal/private/protected so the diff tool can decide itself; default typedoc hides private/protected? it keeps them out of docs only when set; default excludeInternal=false, but the explicit flags are harmless).
API Extractor: `npx tsc -p tsconfig.json --outDir build-dts` then `npx api-extractor run --local` with api-extractor.json: `mainEntryPointFilePath` = built `.d.ts` entry, `docModel.enabled=true`, `apiJsonFilePath=out/<unscopedPackageName>.api.json`, apiReport/dtsRollup/tsdocMetadata disabled.

## Required input
- TypeDoc: entry point(s) (source `.ts` or `.d.ts`) plus tsconfig. The entry MUST be covered by the tsconfig `include`/`files`, else "Unable to find any entry points". Relative imports must resolve under the project's moduleResolution (with node22/NodeNext config, `export * from './x'` without `.js` silently produced empty `reference`/variable stubs, not an error).
- API Extractor: built `.d.ts` entry (needs a prior tsc declaration build) + api-extractor.json; one entry per package, so package.json `exports` subpaths need one run each.
- Output: single JSON file per entry-point set (`out/typedoc.json`; one project, multiple entryPoints become top-level module children).

## TypeDoc field inventory (observed in probe)
Top level: `schemaVersion`, `id`, `name`, `variant:"project"`, `kind:1`, `children[]`, `groups`, `packageName`, `readme`, `symbolIdMap` (id -> {packageName, packagePath, qualifiedName}), `files` ({entries, reflections}).
Every reflection: `id,name,variant,kind,flags,sources[{fileName,line,character}],comment?`. `kind` is a numeric bitflag enum (Namespace 4, Enum 8, Variable 32, Function 64, Class 128, Interface 256, Constructor 512, Property 1024, Method 2048, Accessor 262144, TypeAlias 2097152, Reference 4194304, TypeParameter 131072, Parameter 32768, TypeLiteral 65536).
- Class: `children` (constructor, properties, methods, accessors incl. `getSignature`/`setSignature`), `typeParameters` (with `type`=constraint, `default`), `extendedTypes`, `implementedTypes`, inherited members flagged `isInherited` plus `inheritedFrom`/`overwrites`. Abstract: `isAbstract`; static: `isStatic`.
- Visibility: flags `isPrivate`, `isProtected`, `isPublic` (only present when explicit), `isReadonly`, `isOptional`, `isStatic`, `isAbstract`, `isConst`, `isRest`. Constructor parameter properties (`public name`) appear as properties on the class.
- Interface: properties/methods with flags, `extendedTypes` (with typeArguments), `typeParameters`, `indexSignatures`, `signatures` (call/construct).
- Type alias: `type` node tree. Node kinds seen: `intrinsic`, `literal`, `union`, `intersection`, `array`, `tuple` + `namedTupleMember`, `reference` (with `target` id or external {packageName,qualifiedName}, `typeArguments`, `refersToTypeParameter`), `reflection` (inline object type -> `declaration`), `conditional` (checkType/extendsType/trueType/falseType), `mapped` (parameter, parameterType, templateType, optionalModifier/readonlyModifier), `indexedAccess`, `typeOperator` (keyof etc.), `templateLiteral`, `predicate` (asserts/is), `query` (typeof).
- Enum: `children` members with `type` literal value (`defaultValue` null; const enum = same kind 8, flag isConst).
- Function/method: `signatures[]` each with `typeParameters`, `parameters[{name,type,flags.isOptional,isRest,defaultValue}]`, return `type`, `comment`. Overloads = multiple entries in `signatures` (implementation signature omitted, correct).
- Variable: `type`, `defaultValue` (literal value, or `"..."` when complex), `flags.isConst`; `let` has no isConst. Arrow-function consts are emitted as kind 64 Function with a signature.
- Namespace: kind 4 with `children`. `export * as ns` becomes a namespace.
- Re-exports: `export { X as Y } from` -> `variant:"reference"`, kind 4194304, `target` = id of the original reflection (resolvable via symbolIdMap). `export *` is flattened: members appear directly as children of the entry (no marker that they came from `export *`). Default exports of a re-exported module are not carried by `export *` (correct TS semantics; `export default` of the entry itself is a child named `default`).
- Docs/tags: `comment.summary`, `blockTags[{tag:"@deprecated", content}]`, `modifierTags[]` (`@internal`, `@public`, `@beta`, `@alpha`, `@readonly`...). For functions the comment lives on the signature, not the reflection; for classes on the reflection.
- Declaration merging: two `interface Merge` declarations are merged into one reflection with both properties.

## Missing or lossy for breaking-change detection
- Types are rendered as an AST of the TypeScript type as written/inferred; no resolved/expanded types (utility types like `Partial<T>` stay as references; no assignability info; the adapter must do its own structural comparison).
- Inferred types are included when the checker infers them (e.g. `let inferred` shows object type), but large/complex ones collapse to `"..."` in `defaultValue`, and anonymous types get synthetic `__type` names/ids that change between runs (ids are not stable across runs; compare by path/qualifiedName, never by id).
- Interface call + construct signatures: only one of the two survived in `signatures` (`new (x)` and `(y)` both declared, length 1) -> lossy.
- `export *` conflicts/shadowing not reported; provenance of flattened re-exports lost (sources point to the original file only).
- Reference entries only have a numeric `target`; the adapter must resolve through ids.
- Default parameter value is a source-text string, and parameter `b = 3` gets `defaultValue:"3"` without `isOptional` (the adapter must infer optionality from defaultValue). API Extractor marks it `isOptional`.
- `private` members are present (flag `isPrivate`) only when not excluded; ES `#private` fields are not distinguished from absence. `@internal` is a modifierTag the adapter must filter itself.
- Decorators, `declare module` augmentation, global augmentation, and `package.json` `exports`/subpath maps are not represented at all: the tool takes entry points, so the user must pass one entry per export subpath, and conditional exports (import/require/types) can't be resolved by it.
- Only the symbols reachable from the entry points are listed; there is no notion of "published files".
- `readonly` arrays/tuples elements and `unique symbol` details only through the type tree; getter-only vs setter detection requires checking `getSignature`/`setSignature`.
- Doc comments only; no source-position stability (line numbers change but are irrelevant).

## API Extractor (brief)
- Output `.api.json`, `metadata.schemaVersion` 1011, one package per run, requires built `.d.ts`; entry point must be the `.d.ts`, so `tsc` has to run first and `export *`/re-exports are resolved and flattened by the checker.
- Members: `kind` strings (Class, Interface, TypeAlias, Enum, Function, Variable, Namespace) with `releaseTag` (Public/Beta/Alpha/Internal), `isAbstract`, `isOptional`, `isReadonly`, `isStatic`, `overloadIndex` (overloads are separate members, e.g. two `ov`), `typeParameters`, `parameters`.
- Types are NOT structured: `excerptTokens` is the declaration text split into tokens, with references to canonical names on reference tokens. The adapter would need to parse TypeScript signatures out of text. Default values are lost (default param becomes `b?: number`), private/protected hidden by `.d.ts`, `@internal` symbols can be present with releaseTag Internal.
- Pros: good for release tags and rolled-up packages; cons: text-only types, warns (ae-missing-release-tag) for every undocumented export, rejects `export default` at entry in some configs, requires `.d.ts` builds.

## Verdict
Usable as-is (TypeDoc JSON, `schemaVersion` 2.0 inside file; stable enough that typedoc 0.28 documents the `JSONOutput` types). It is the best fit: structured type AST, flags, tags, overloads, inheritance. The adapter must handle the numeric kind enum, id->target resolution, synthetic `__type` names and the lossy points above (call/construct signature loss, defaultValue-implies-optional). API Extractor is a weaker fallback because types are text only. No custom emitter written; an optional emitter built on the TypeScript compiler API would only be needed to recover call/construct signatures, exports-map resolution and resolved types.

## Format stability
TypeDoc embeds `schemaVersion: "2.0"` (changed with major JSON changes, e.g. 0.26+); older TypeDoc versions use different shapes, so pin typedoc and check `schemaVersion` in the adapter. API Extractor uses `metadata.schemaVersion` 1011 with `oldestForwardsCompatibleVersion` 1001.

## Samples (/Users/mridang/Junk/super-ast/languages/typescript/fixtures/samples/)
- typedoc-eslint-defaults.json (11KB, full): real repo.
- typedoc-probe-all-constructs.json (72KB, full): every construct above.
- api-extractor-probe.api.json (105KB, full).
- probe-shapes.ts, probe-index.ts: the source used.
