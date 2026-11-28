# super-ast

Detect breaking API changes across languages. Each language's own documentation or
reflection tool emits JSON describing the public API; a Rust binary reads that JSON and
normalises it into one language-agnostic snapshot that can be checked and queried.

```
your project ──(language tool)──▶ tool JSON ──(super-ast import)──▶ snapshot.json ──▶ check
                                                                 └─(super-ast ir import)─▶ IR database ──▶ ir check
```

The Rust binary never spawns a process and never needs a language runtime. Generating the
tool JSON is a normal step in the project's own toolchain (the commands below).

## Using the binary

```bash
super-ast import <language> <input>... [-o snapshot.json]
super-ast check <snapshot.json>... [--policy policy.toml] [--format text|json] [--all-reaching]
super-ast verify <input>... <language> [--format json|html|xml] [--examples N]
super-ast ir import <language> <input>... [--format json|html|xml] --db <file.db>
super-ast ir check <old.db>#<snapshot> <new.db>#<snapshot> --language <language> [--format text|json]
super-ast ir rules --language <language>
```

`<language>` is one of: `java dotnet php python ruby typescript go rust swift dart`. `import` takes exactly
one input, except `swift`, which takes every symbol-graph file of the package (`adapt_many`). Without `-o`
the snapshot goes to stdout. Snapshots follow `src/model.rs` (`schema_version` 1).

`check` loads each snapshot separately, applies the policy and prints the API leaks it finds. Exit code:
`0` no findings, `1` findings, `2` usage or I/O error (bad flag, unreadable file, invalid policy).
`--format json` prints one array of objects (`snapshot`, `rule`, `symbol`, `exposed`, `origin`, `path`,
`hint`). `--all-reaching` is the raw view, see below.

`verify` re-reads the raw input and lists every JSON leaf or HTML text node that no stored row represents.

`ir import` writes a snapshot into the normalised IR tables of a SQLite file and prints its id. `ir check`
runs the breakage rules registered for the language over two stored snapshots, and exits `1` when a finding
is breaking. `ir rules` lists those rules. The rules for each language are in `src/ir/rules/`, and the
breaking kinds they implement are in `languages/<lang>/rules/breaking.txt`.

## Step 1: generate the tool JSON

Run everything through devbox (`devbox run -- <cmd>`) so tool versions are pinned. Paths
below assume this repository is checked out at `$SUPER_AST`. Per-language findings, field
inventories and known gaps are in `research/<language>.md`; real outputs are in
`languages/<language>/fixtures/samples/`.

| Language | Tool | Needs as input | Verdict |
|---|---|---|---|
| Java | custom Javadoc doclet (`languages/java/code/extractor`) | sources + dependency jars | custom emitter |
| .NET | DocFX `exportRawModel` (`docfx`) | built DLLs (`dotnet build`) | stock tool |
| PHP | BetterReflection emitter (`languages/php/code/extractor`) | sources + the project's `vendor/` | custom emitter |
| Python | Griffe `griffe dump` | sources | stock tool |
| Ruby | YARD + RBS emitter (`languages/ruby/code/extractor`) | sources, `sig/*.rbs` | custom emitter |
| TypeScript | TypeDoc `--json` | sources + tsconfig | stock tool |
| Go | pkgsite HTML (`golang.org/x/pkgsite` v0.7.0, pkg.go.dev layout) | module served locally | stock tool |
| Rust | rustdoc JSON, or the HTML of stable `cargo doc` | a lib crate; nightly only for JSON | stock tool |
| Swift | SwiftPM symbol graphs | a buildable SwiftPM package | stock tool |
| Dart | analyzer emitter (`languages/dart/code/extractor`) | `dart pub get` done | custom emitter |

### Java
```bash
# project root; needs jdk and maven in devbox
devbox run -- "$SUPER_AST/languages/java/code/extractor/run.sh" "$SUPER_AST/languages/java/code/extractor" api.json
```
Compiles the doclet, resolves the classpath with Maven, runs `javadoc -doclet JsonDoclet -protected`.
Generated sources must already exist.

The HTML that `javadoc -d` writes is read too, with no doclet: `javadoc -quiet -package -d html-out <sources>`
then `super-ast import java html-out`. The directory's class pages and `constant-values.html` are read, and
`ext.html_omits` on each symbol lists what the pages do not show (`@hidden`/`@internal` tags, annotations javadoc
does not print, `synchronized`/`native`, parameter annotations, an enum's sealed flag).

### .NET
```bash
# project root; the .NET SDK and docfx come from devbox
devbox run -- dotnet build src/<Project> -c Release -f <tfm> -o bin
# docfx.json: metadata from bin/<Assembly>.dll with includePrivateMembers and disableDefaultFilter,
# build with exportRawModel and rawModelOutputFolder "raw" (see languages/dotnet/fixtures/leakdemo/docfx.json)
devbox run -- docfx docfx.json
super-ast import dotnet raw/api/*.raw.json -o api.json
```
One run per target framework. The raw model is the JSON DocFX writes for the same model as its YAML.
The HTML from the same `docfx build` is also read: `super-ast import dotnet --format html site/api`
(one page per type; enum member values are not in the HTML, see `src/languages/dotnet/mod.rs`). The JSON
stays the default. Visibility and EditorBrowsable filtering are applied by the adapter,
which is why the metadata run includes private members and disables DocFX's default filter.
`languages/dotnet/code/extractor` is a reflection emitter kept as a reference only; the default path does not use it.

### PHP
```bash
devbox run -- composer install --no-dev
# once, in a tool directory: composer require roave/better-reflection, then copy dump-api.php in
devbox run -- php -d memory_limit=-1 dump-api.php <project-root> lib out/api.json
```
The target's `vendor/` is required (parents and interfaces must resolve). Slow on big trees
(minutes). phpDocumentor has no JSON output.

### Python
```bash
# python in devbox; pip install griffe into a venv
devbox run -- griffe dump -s . <package> -o griffe.json
```
Static analysis, nothing is imported.

### Ruby
```bash
# ruby in devbox; gem install yard rbs into a project-local GEM_HOME
devbox run -- ruby "$SUPER_AST/languages/ruby/code/extractor/emit.rb" <root> out.json [lib_glob] [sig_dir]
```
The HTML path reads `yard doc` output instead (default template, YARD 0.9.x): `yard doc -o doc 'lib/**/*.rb'`
then `super-ast import ruby doc --format html`. It has no RBS, so signatures, RBS-only types and overloads
are absent, and protected and private members appear only when yard doc runs with `--protected --private`.

### TypeScript
```bash
# nodejs in devbox; npm install typedoc project-locally
devbox run -- npx typedoc --json out/typedoc.json --entryPoints src/index.ts --tsconfig tsconfig.json \
  --skipErrorChecking --excludeInternal false --excludePrivate false --excludeProtected false
```
The entry point must be inside the tsconfig `include`. One run per `package.json` export subpath.

The same run with `--html out/typedoc` (the same flags, no `--json`) writes TypeDoc's HTML pages, which
`super-ast import typescript out/typedoc --format html` reads directly. JSON stays the default. HTML has no
column numbers, and it does not print a location for some interface and namespace pages, the value of a
literal-typed property, or an interface's call-signature location. The TypeDoc pin is the one in
`languages/typescript/fixtures/leakdemo/lib/package.json` (0.28.20); devbox does not pin npm packages.

### Go
```bash
# pkgsite into a project-local GOBIN (gitignored), from a devbox that has go
devbox run -- sh -c 'GOBIN="$PWD/.gobin" go install golang.org/x/pkgsite/cmd/pkgsite@v0.7.0'
devbox run -- .gobin/pkgsite -http=localhost:8087 /path/to/module &
curl "http://localhost:8087/<module path>" > pkg.html    # one page per package; repeat per package
super-ast import go pkg.html
```
Pages are the default input. pkgsite shows only exported API, so unexported types are not seen (see `src/languages/go/mod.rs`). `languages/go/code/extractor` (a go/packages JSON dump) is no longer the default; it is kept only for comparison runs and is read when given a `.json` file. The host GOOS/GOARCH decides what pkgsite sees; run once per target platform if the API differs.

### Rust
```bash
devbox run -- cargo +nightly rustdoc --lib -- -Z unstable-options --output-format json
# output: target/doc/<crate>.json   (add --features / --all-features / -p <crate> as needed)
```
Binary-only crates have no API. The rustdoc JSON `format_version` must match what the adapter
supports (61 at the time of writing).

The HTML that stable `cargo doc` writes is read too, with no nightly: `cargo doc --no-deps --lib`,
then `super-ast import rust target/doc/<crate>/` (the directory, not `index.html`). Crates that need
a nightly feature to build cannot be documented on stable, so they still need the JSON path.

### Swift
```bash
devbox run -- swift package dump-symbol-graph --skip-synthesized-members --skip-inherited-docs
# output: .build/<triple>/symbolgraph/<Module>.symbols.json (one per module + <Module>@<Ext>.symbols.json)
```
Add `--include-spi-symbols`, `--emit-extension-block-symbols` or `--minimum-access-level package`
when the API needs them.

### Dart
```bash
devbox run -- bash -c 'cd "$SUPER_AST/languages/dart/code/extractor" && dart pub get && dart run bin/extract.dart <pkg_dir> > api.json'
```
Run `dart pub get` in the target package first. `dart doc` JSON is only a search index.

## Step 2: import

```bash
super-ast import java api.json -o java.snapshot.json
super-ast check java.snapshot.json --policy policy.toml
```

## Policy

`check` applies a TOML policy (`--policy`, optional; without one there is no allow-list and the default
mode applies). Unknown keys are an error.

```toml
[policy]
allow_external = ["Psr\\Http\\Message\\*", "java.*", "dep::Headers"]   # globs, `*` matches anything
public_api_markers = []        # e.g. ["@api"] switches on EXPLICIT mode
internal_markers = []          # extends the per-language defaults
# default_internal_markers = false   # optional: drop the per-language defaults
```

`examples/policy.toml` is a worked example.

**Public API.** A symbol is public API when it is `public` or `protected`, everything containing it is too,
and it is not internal. Default mode stops there. In explicit mode (`public_api_markers` is non-empty) it
must also carry a marker (in `annotations`, at the start of a `docs` line, or on an ancestor); public but
unmarked symbols are then "internal API". A symbol is internal when the snapshot says so or an
`internal_markers` entry matches. Defaults per language: `@internal` (php, ruby, java, typescript, dart),
`@api private` (ruby), `doc(hidden)` (rust), a `/internal/` path in the id (go). Prose that merely mentions
a tag mid-sentence does not count; a docs line has to start with it.

**Reachability.** From each public-API symbol the check follows every type named in a signature, field,
base type or bound (including generic arguments), then through any hidden symbol it reaches. Two rules:

| Rule | Reported when |
|---|---|
| `dependency_leak` | a public-API symbol reaches a type whose origin is `external` and that no `allow_external` glob accepts. `type_param` and `builtin` types are never leaks. |
| `internal_leak` | a public-API symbol reaches a symbol of the library that is not public API (once per path, at the first such symbol). |

`allow_external` globs are matched against the type's target id, its text, and each package prefix of
them (`dep.*` accepts `dep.Headers`).

**Reporting.** Each finding carries the shortest path (depth at most 12) from the public symbol to the
leaked type, and for dependency leaks the `allow_external` line that would accept it. A finding is
attributed to the public symbol whose own signature starts that path: the walk does not pass through other
public-API symbols (they report for themselves), so the enclosing classes and packages that merely inherit
the reach are not listed. `--all-reaching` lifts that and prints every enclosing symbol too.

**Known limits of the demo snapshots** (`spike/data/leakdemo-*`): TypeScript's unexported `Hidden` has no
symbol; rust's `doc(hidden)` is absent from rustdoc JSON; dotnet and swift plant a public type marked
internal because a true internal leak cannot compile. Types the extractor could not resolve are not
checked (origin `unknown`).

## Known gaps shared by every language

- Behavioural changes behind an unchanged signature are invisible to any API tool.
- The public API can depend on build configuration (cargo features, Go build tags, `#if os`,
  target frameworks). Generate both versions with the same configuration.
- Types are mostly kept as written (`TypeRef.text`); structural comparison is the IR rules' job.
- Anything an adapter cannot map is listed in `Snapshot.unresolved` instead of being dropped.

## Layout

```
src/model.rs         shared snapshot schema
src/check/           policy, SQLite engine (built with sea-query) and report for `super-ast check`
examples/policy.toml sample policy
tests/check.rs       CLI tests (spawn the built binary)
src/ir/              normalised IR tables, the typed breakage rules (src/ir/rules/) and the `ir` command
tests/ir.rs          CLI tests for the `ir` command
tests/store.rs       CLI tests for `import --db` and `verify`
src/store/           SQLite store of raw inputs and snapshot facts (`import --db`, `verify`)
src/adapters/mod.rs        dispatch by language and input format (shared)
src/languages/<lang>/mod.rs  tool JSON or HTML -> Snapshot, plus any language-only helpers
languages/<lang>/code/extractor  small emitters where the stock tool has no usable JSON
languages/<lang>/rules/      breaking kinds (breaking.txt), read by the IR rules
languages/<lang>/fixtures/   the leak-demo package, its snapshots, and real tool output (samples/)
languages/<lang>/benchmarks/ labels and cases, where the language has them
research/<lang>.md           how it was validated, field inventory, gaps
```
