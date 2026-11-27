# Java public-API extraction

Verdict: stock Javadoc emits NO JSON (HTML only; the JDK has no JSON doclet). A ~110-line custom doclet
(`languages/java/code/extractor/JsonDoclet.java`, `jdk.javadoc.doclet` API, JDK 25) works and was run end to end. Verdict: needs custom emitter (small, stable, no deps).

## Tool
OpenJDK Zulu 25.28 (`java 25`, `javadoc` 25) + Maven 3.9.9, both from devbox. Only Maven use is
`dependency:build-classpath` so Javadoc can resolve third-party types. (Bytecode alternative not needed.)

## devbox.json
```json
{ "packages": ["jdk@25", "maven@latest"] }
```
(The repo's own devbox.json already pins `jdk@25`, `maven@latest`; a JDK >= the project's `<release>` is required.)

## Commands (from project root, repo = zitadel/client-java @ cf0d25c8)
```bash
devbox run -- /path/to/super-ast/languages/java/code/extractor/run.sh /path/to/super-ast/languages/java/code/extractor api.json
```
run.sh does: `javac -d build JsonDoclet.java`; `mvn -q -B dependency:build-classpath -Dmdep.outputFile=build/cp.txt`;
`find src/main/java -name '*.java' > build/sources.txt`;
`javadoc -quiet -docletpath build -doclet JsonDoclet -protected -cp "$(cat build/cp.txt)" -o api.json @build/sources.txt`.
Verified: ran in 5s (excluding dep download). Full output: `api.json` 4.6 MB, 1454 types, 9840 members.

## Input
Source files (`src/main/java`) plus dependency jars on the classpath (needs a one-time dependency resolution; does not need compiled classes).
Javadoc parses sources only, so generated sources must exist beforehand. `-protected` = public + protected only
(package-private and private are excluded by the tool, i.e. visibility filtering is done for us).

## Output
Single file, path given by `-o`. Shape: `{"format":"java-api/1","types":[Type...]}` (format string is ours; versioned by us).
Sample: `languages/java/fixtures/samples/api-sample.json` (34 KB, 7 types: enums, generics, nested builder, deprecated, interface).

### Type
`kind` (CLASS/INTERFACE/ENUM/RECORD/ANNOTATION_TYPE), `qualifiedName`, `nesting` (TOP_LEVEL/MEMBER), `modifiers[]`
(public, abstract, final, sealed, static...), `annotations[]` (full source strings e.g. `@com.fasterxml.jackson.annotation.JsonValue`),
`deprecated` (true for @Deprecated or @deprecated tag), `doc` (raw comment text or null),
`typeParameters[{name,bounds[]}]`, `superclass` (string with generics, null for interfaces), `interfaces[]`, `permits[]`, `members[]`.
Nested types are emitted as separate top-level entries (qualifiedName `Outer.Inner`, nesting MEMBER).

### Member
- Common: `kind` (METHOD, CONSTRUCTOR, FIELD, ENUM_CONSTANT), `name`, `modifiers[]`, `annotations[]`, `deprecated`, `doc`.
- Method/constructor: `typeParameters[{name,bounds}]`, `returnType` (string, generics kept), `varArgs`, `default`
  (interface default method), `defaultValue` (annotation element default), `parameters[{name,type,annotations}]`, `throws[]`.
- Field: `type`, `constantValue` (compile-time constant for static final primitives/strings, else null).

## Missing / lossy for breaking-change detection
- Types are flat strings (`java.util.List<com.x.Foo>`), not structured; the Rust adapter must parse generics.
- Annotation values only as source text (no structured args); `@Deprecated(since=..., forRemoval=...)` is not split out
  (visible in annotations string; `deprecated` is a single bool).
- Inherited members are NOT listed (only declared ones); the adapter must walk superclass/interfaces across types,
  and external supertypes (JDK/3rd-party) are unknown. Implicit members (enum values()/valueOf, default ctor) ARE listed.
- No source locations, no module info (module-info exports not captured), no package-level docs/deprecation.
- Javadoc `@since`, `@throws` descriptions, `@param` only inside raw `doc` text (not parsed).
- Parameter names come from source (fine), but are not API-significant in Java.
- Record components, enum-constant ordinal/order: members keep declaration order, so ordinal is derivable; record components appear
  only as accessor methods/fields (no `recordComponents` key).
- `throws` lists only declared (checked + declared unchecked) exceptions; unchecked ones undeclared are invisible (inherent).
- Package-private/private excluded by flag; `@hidden`/`@apiNote` internal markers not emitted (Javadoc `-protected` honours `@hidden`
  by dropping the element silently). Packages with `@Internal`-style annotations are only visible via annotations strings.
- Constants: only `static final` compile-time constants; non-constant initializers are not emitted.
- Sealed `permits` emitted; non-sealed/`strictfp` come through modifiers.
- Source-based: types defined in generated sources/Lombok-style annotation processing are invisible unless generated first.

## Stability
Doclet API (`jdk.javadoc.doclet`) is a supported, stable public API since JDK 9; `Doclet.getSupportedSourceVersion` handles
future versions. Output schema is ours (`format: java-api/1`); bump on change. Keys are stable and ordered; output is deterministic
(declaration order). Run with a JDK at least as new as the project's `release`.
