# .NET / C# public API extraction

Sample: zitadel/client-dotnet (Zitadel.Client, net9.0;net10.0, 1453 public/protected types incl. nested).
Verdict: **needs custom emitter.** DocFX works only from built DLLs, emits YAML (not JSON) and loses modifiers, attributes, constraints and nullability as structured data. A ~300-line reflection emitter (`languages/dotnet/code/extractor/`) was written and verified.

## Tooling
- .NET SDK 10.0.300 (`dotnet-sdk_10@latest`), DocFX 2.78.4 (`docfx@latest`) - both from the repo's own devbox.json. Emitter uses NuGet `System.Reflection.MetadataLoadContext` 9.0.0 (restored by dotnet, not a global install).
- devbox.json (the repo's own, unchanged): packages `dotnet-sdk_10@latest`, `docfx@latest`, `github:mridang/nixpkgs#qodana` (not needed). Env: `NUGET_PACKAGES`, `DOTNET_CLI_HOME`, `DOTNET_ROLL_FORWARD=Major`. Minimal set for this job: `dotnet-sdk_10@latest` only (docfx only for the comparison).

## Input
Built DLL (+ its dependency DLLs in the same dir, + optional XML doc file). Source is NOT enough: DocFX on the .csproj fails (`CS8795`, GeneratedRegex source generators are not run by DocFX's Roslyn workspace; the repo's docfx.json also targets `net8.0`, which the project does not have). Building from source first is required, so the generation step belongs in the user's toolchain, not the Rust binary.

## Commands (from the project root, i.e. the client-dotnet checkout)
```bash
devbox run -- dotnet publish src/Zitadel.Client -c Release -f net10.0 \
  -p:GenerateDocumentationFile=true -p:TreatWarningsAsErrors=false -o pub
devbox run -- dotnet run --project <super-ast>/languages/dotnet/code/extractor -- \
  pub/Zitadel.Client.dll api.json pub/Zitadel.Client.xml pub
```
Args: `<assembly.dll> <out.json> [docs.xml|-] [extra reference dirs...]`. `publish` is used (not `build`) so dependency DLLs land next to the assembly for MetadataLoadContext. `GenerateDocumentationFile` is needed because the project does not emit XML docs by default; `TreatWarningsAsErrors=false` because the repo turns doc cref warnings (CS0419) into errors.
DocFX comparison (works, but YAML): `devbox run -- docfx metadata docfx-dll.json` with `{"metadata":[{"src":[{"src":"src/Zitadel.Client/bin/Release/net10.0","files":["Zitadel.Client.dll"]}],"dest":"api"}]}` -> 1459 `*.yml` files, 45 MB.

## Output
`api.json`, single file, 9.2 MB full for this repo (1267 classes, 183 enums, 3 interfaces; ~170 KB for 24 types in `languages/dotnet/fixtures/samples/api.sample.json`, structure unmodified, only the type list trimmed). Schema tag `dotnet-api-dump/1`. Only DeclaredOnly members; internal/private are excluded; protected / protected internal are kept.

## Field inventory (custom emitter)
Root: `schema, assembly, version, targetFramework, references[], types[]`.
Type: `kind` (class/struct/interface/enum/delegate), `name, fullName` (generic arity as `Name`N`), `namespace, declaringType, visibility, modifiers` (static/abstract/sealed), `isReadonlyStruct, generics[], baseType, interfaces[]` (all, flattened incl. inherited), `attributes[], obsolete, doc` (XML `<summary>` only), enum: `underlyingType, isFlags`, `members[]`.
Generics: `name, variance (in/out), constraints[]` (class, struct, new(), type constraints).
Member common: `kind` (constructor/method/operator/property/indexer/field/enumMember/event), `name, id` (DocFX/ECMA commentId, e.g. `M:Ns.T.Foo(System.String)`), `visibility, modifiers` (static/abstract/virtual/override/sealed override/const/readonly), `attributes[] {type,args,named}`, `obsolete` (message or null), `doc`.
Method/ctor: `parameters[] {name, position, type, modifier (ref/out/in/params), nullable, hasDefault, default}`, `returnType, returnNullable, generics[], isExtension, isAsync`.
Property/indexer: `type, nullable, getter, setter` (individual visibility or null), `setterIsInit, parameters` (indexer).
Field/enumMember: `type, nullable, constantValue`.
Event: `type`.
Nullability: `annotated | notAnnotated | oblivious | null` (null = value type). Decoded from NullableAttribute / NullableContext.

## DocFX YAML fields (for comparison)
uid, commentId, type (Class/Method/...), syntax.content (full C# signature string incl. modifiers and defaults), syntax.parameters[{id,type}], syntax.return.type, inheritance, implements, inheritedMembers, derivedClasses, namespace, assemblies, summary/remarks/example, `typeParameters` and constraints only inside the `content` string. Nullability appears only as `?` in `name`/`content`. Attributes are not emitted. `isExternal` references list, `href`.

## Missing / lossy (custom emitter)
- Nullability only top-level (first flag); nested generic arguments (`List<string?>`) not decoded; nullability attributes beyond Nullable (`[NotNull]`, `[MaybeNull]`, `[AllowNull]`) appear as plain attributes.
- `constantValue` / `default` / attribute args are strings (type lost: `"0"` vs `0`; enum defaults print as underlying numbers).
- Generic type names use CLR form (`ApiResult`1`); generic parameter positions in `id` follow commentId convention.
- Only `<summary>` docs; params/returns/remarks/exceptions dropped. `[Obsolete(error: true)]` flag is in attributes args, not a separate field.
- `required`, `scoped`, `ref struct` (`IsByRefLike`), `unmanaged` and `new` hiding are hidden or not modelled; `abstract override` and `override` vs `new virtual` detection is heuristic (NewSlot).
- Interfaces list is flattened; direct vs inherited interfaces indistinguishable. Default interface methods untested.
- Records, `init` accessors modelled; record synthesized members (`<Clone>$`, `PrintMembers`) are kept if public/protected.
- Source-only info (partial classes, source locations, parameter defaults that are expressions) not available; this is binary-level API.
- Multi-targeting: one run per TFM; per-TFM `#if` API differences require separate dumps.
- The sample lib has no `[Obsolete]`, so the obsolete path is only exercised structurally.

## Missing in DocFX (why not usable as-is)
YAML only (no JSON option); source mode broken with source generators; no machine-readable modifiers (static/virtual/abstract/sealed) or visibility except by parsing `syntax.content`; no attributes or obsolete; constraints only textual; no accessor-level visibility (`{ get; }` string); no nullable annotations structurally; inherited members as uid list.

## Stability / versioning
DocFX YAML (`YamlMime:ManagedReference`) is not versioned as a contract and has changed between majors (v2 -> v2.7x). The custom schema carries `schema: dotnet-api-dump/1`; bump on breaking change. Output is ordered (types by ordinal FullName, members by reflection order: ctors, methods, properties, fields, events); sort in the adapter, not relied upon. Tool pin: .NET SDK 10.0.300, MetadataLoadContext 9.0.0.

## Verified
Ran in a scratch copy: publish OK, emitter produced 1453 types / 9.2 MB (`24 types / 169 KB` sample committed). Original repo untouched; scratch dir removed.
