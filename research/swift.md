# Swift public API extraction (symbol graphs)

Verdict: GOOD. `swift package dump-symbol-graph` gives complete, stable-ish JSON for the public surface; `diagnose-api-breaking-changes` works but is text-only.

## Tool and toolchain
- `swift package dump-symbol-graph` (SwiftPM 6.2.4, wraps `swift-symbolgraph-extract`), Swift 6.2.4 (swift-6.2.4-RELEASE). Symbol graph formatVersion 0.6.0.
- Works with devbox (nix): packages `swift@6.2.4`, `swiftPackages.swiftpm@6.2.4`, `apple-sdk_26@26.5` (as in the sample repo devbox.json); first `devbox run` downloads ~7 min from cache.nixos.org. The Xcode 26.2 toolchain (/usr/bin/swift, Swift 6.2.4) also works identically (same output modulo ~100 bytes).
- The command does a full `swift build` first, so dependencies must resolve (network) and the package must compile.

## Commands
```
cd <package>
devbox run -- swift package dump-symbol-graph --skip-synthesized-members --skip-inherited-docs
# optional: --pretty-print, --emit-extension-block-symbols, --minimum-access-level package|internal, --include-spi-symbols
```
Output: `.build/arm64-apple-macosx/symbolgraph/<Module>.symbols.json` (one per library module, plus the test-bundle module; path arch dir differs per platform, `.build/<triple>/symbolgraph`). Extensions of external types appear in `<Module>@<ExtendedModule>.symbols.json` when present (none in sample).
Input: a SwiftPM package (Package.swift). Only targets with public API produce files; the generated `*PackageTests.symbols.json` is empty noise.
Breaking-change check: `devbox run -- swift package diagnose-api-breaking-changes <baseline-git-ref>` (verified: detects `func DockerContainer.withBindPorts(_:_:) has been removed`; prints text, exit 1; no JSON; needs git baseline in the repo).

Sizes (sample repo, full): Core 2.0MB pretty / 1.0MB compact with `--skip-synthesized-members` (598 symbols), Compose 143KB (65 symbols). Samples: Compose full; Core trimmed to first 60 symbols and their relationships (compact JSON).

## JSON structure
Top: `metadata{formatVersion{major,minor,patch},generator}`, `module{name,platform{architecture,vendor,operatingSystem{name,minimumVersion}}}`, `symbols[]`, `relationships[]`.

Symbol: `kind{identifier,displayName}`, `identifier{precise (USR),interfaceLanguage}`, `pathComponents` (qualified path), `names{title,subHeading fragments}`, `declarationFragments[]` (typed tokens: keyword/identifier/typeIdentifier with preciseIdentifier/externalParam/internalParam/genericParameter/text), `accessLevel`, `location{uri,position}` (ABSOLUTE file URI; ~92% of symbols), `docComment{lines[]}`, `functionSignature{parameters[{name,declarationFragments}],returns[]}`, `swiftGenerics{parameters,constraints}`, `availability[]`, `swiftExtension{extendedModule,typeKind}`.

Kinds seen: swift.struct/class/enum/protocol/typealias, enum.case, init, method, type.method, func, func.op, property, type.property, var. (Also exist: associatedtype, subscript, type.subscript, macro, actor appears as swift.class.)
Access levels seen: public, open (package/internal only with --minimum-access-level; default public).
Relationships seen (counts Core): memberOf 519, conformsTo 122, overrides 11, inheritsFrom 8, requirementOf 8. Also in format: optionalRequirementOf, defaultImplementationOf, extensionTo (block symbols).  Each has source/target USR, `targetFallback` for external types, `sourceOrigin` for inherited/synthesized members.

## What it captures
- Parameters with labels, types, default values (as source text in fragments, e.g. `dockerClient: DockerClient? = nil`, `file: StaticString = #fileID`), `async`, `throws`/`rethrows`, `static`, `final`, `nonisolated`, `@discardableResult`, `@escaping`, `any`/existential, `isolated`; return types.
- Generics: `swiftGenerics.parameters` + `constraints`; where-clauses also in declaration text (`where T : Sendable`).
- Inheritance/conformance/override/protocol-requirement relationships (USR-linked).
- Doc comments (339/619 symbols), deprecation/availability via `availability[]` (only synthesized stdlib members in the sample; none authored).
- Enum cases, protocol requirements, operators.

## Missing or lossy
- `@frozen`, `@inlinable`, `@usableFromInline`, `@_spi`: attributes are NOT in declarationFragments for these (none appeared); SPI symbols are dropped unless `--include-spi-symbols` (then marked by `spi` field); frozen-ness absent. Only `@discardableResult`, `@MainActor`-style attrs that show in fragments survive.
- Extensions: by default members of extensions on external types (e.g. `Error.localizedDescription` synthesized on AuthParseError) are folded onto the type with `swiftExtension`; extension blocks themselves and extension constraints (`extension X where T: P`) appear only with `--emit-extension-block-symbols` (verify with `swiftConstraints` field).
- Synthesized/inherited members from stdlib protocols and superclasses are emitted as `identifier.precise` containing `::SYNTHESIZED::`: noise; use `--skip-synthesized-members` (removed 21 here) and filter on `sourceOrigin`.
- Minimum access level is a flag, default public; `open` vs `public` is distinguishable, `package` requires the flag. Internal-but-@testable not included.
- `location.uri` is absolute and machine-specific: normalize/ignore.
- Conformance conditions, `Sendable` inference, actor isolation (`@MainActor` on types), result builders, property wrappers and macro expansion are only partly visible via fragments; no semantic type resolution beyond `preciseIdentifier` on type tokens.
- Types are fragment strings, not a structured type tree; the adapter must parse or compare fragments.
- Multiple files per package; cross-module extensions go to `A@B.symbols.json`.
- Generates a spurious test-bundle graph; platform-specific (`#if os`) APIs appear only for the built target platform.
- Requires successful build; Linux/Apple builds can differ (conditional compilation).

## Stability
formatVersion 0.6.0 (pre-1.0, minor bumps are additive: 0.5 -> 0.6 added fields). Defined in swiftlang/swift-docc-symbolgraph-kit; consumed by DocC. Adapter should tolerate unknown fields and check major==0.

## Recommendation
Use `dump-symbol-graph --skip-synthesized-members` per module; diff on USR (`identifier.precise`) plus declarationFragments and relationships. Complement with `diagnose-api-breaking-changes` only as a cross-check.
