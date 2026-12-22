# breakdance

Detect breaking API changes across languages. Each language's own documentation tool writes the
public API as HTML; a Rust binary reads that output and
normalises it into one language-agnostic snapshot that can be checked and queried.

```
your project ──(language tool)──▶ tool output ──(breakdance import)──▶ snapshot.json ──▶ check
                                                                 └─(breakdance ir import)─▶ IR database ──▶ ir check
```

The Rust binary never spawns a process and never needs a language runtime. Generating the
tool output is a normal step in the project's own toolchain (the commands below).

## Using the binary

```bash
breakdance import <language> <input>... [-o snapshot.json]
breakdance check <snapshot.json>... [--policy policy.toml] [--reporter <name>[:<path>]]... [--all-reaching]
breakdance verify <input>... <language> [--format html|json] [--examples N]
breakdance ir import <language> <input>... [--format html|json] --db <file.db>
breakdance ir check <old.db>#<snapshot> <new.db>#<snapshot> --language <language> [--reporter <name>[:<path>]]... [--source-root <dir>] [--repo-files <list>] [--repo-files-base <list>]
breakdance ir rules --language <language>
```

`<language>` is one of: `java dotnet php python ruby typescript go rust swift dart`. `import` takes one
or more inputs. A directory contributes every `.html` or `.htm` file under it, and for Swift every `.json` file too, since DocC's archive keeps its pages as render JSON. `php` takes the HTML
pages of phpDocumentor (`out/classes` and `out/files`), and `rust` takes the HTML pages of `cargo doc`, as a directory or as files. Without `-o` the snapshot
goes to stdout. Snapshots follow `crates/breakdance/src/model/` (`schema_version` 1).

`check` loads each snapshot separately, applies the policy and prints the API leaks it finds. Exit code:
`0` no findings, `1` findings, `2` usage or I/O error (bad flag, unreadable file, invalid policy).
`--reporter json` prints one array of objects (`snapshot`, `rule`, `symbol`, `exposed`, `origin`, `path`,
`hint`), and each object also has the fields listed under [Fields of each finding](#fields-of-each-finding). `--all-reaching` is the raw view, see below.

`verify` re-reads the raw HTML input and lists every HTML text node that no stored row represents. JSON inputs (Swift's archive) are not audited yet.

`ir import` writes a snapshot into the normalised IR tables of a SQLite file and prints its id. `ir check`
runs the breakage rules registered for the language over two stored snapshots, and exits `1` when a finding
is breaking. `ir rules` lists those rules. The rules for each language are in `crates/breakdance/src/languages/<lang>/rules/`.

## Reporters

`check` and `ir check` print their findings through reporters. Choose them with `--reporter <name>[:<path>]`:

- `console` (the default) prints human-readable lines, as the commands always have. Read it in a terminal.
- `sarif` writes a SARIF 2.1.0 log for GitHub code scanning and other SARIF tools. Each result carries the fields listed below in its `properties`.
- `github` prints GitHub Actions workflow commands (`::error` and `::warning`), so each finding that has a file shows as an annotation on the pull request. A finding with no file prints none, because GitHub would put it on `.github`; the other reporters still list it. The title of each annotation is the change code and the name of the changed thing, such as `declaration.removed Parser`.
- `json` prints the findings as JSON, in the same shape that `--format json` printed before. Each finding also carries the fields listed below.

The flag can repeat, and one value can list several reporters separated by commas. Several reporters can run at once, each to its own destination:

```bash
breakdance check snapshot.json --reporter console --reporter sarif:build/api.sarif
breakdance check snapshot.json --reporter console,sarif:build/api.sarif   # the same, in one flag
```

Without a path, `console`, `github` and `json` write to stdout, and `sarif` writes `breakdance.sarif` in the current directory. Give `sarif:-` to send the log to stdout, or name another file with `sarif:<path>`; missing parent directories are created. At most one reporter may write to stdout, except that `github` may share it with `console`. Two reporters cannot write the same file. An unknown reporter name is a usage error (exit `2`) that lists the valid names. Exit codes do not change: `0` clean, `1` findings, `2` usage or I/O error.

A GitHub Actions job can annotate the pull request and upload the SARIF log to code scanning:

```yaml
- name: Check breaking changes
  run: >-
    breakdance ir check old.db#1 new.db#2 --language go
    --reporter github --reporter sarif:results.sarif
- name: Upload SARIF
  if: always()
  uses: github/codeql-action/upload-sarif@v3
  with:
    sarif_file: results.sarif
```

The upload step needs `security-events: write` permission, and `if: always()` lets it run even when the check step fails on a breaking change.

### Fields of each finding

Every finding has the same flat fields, whatever the language or the command. The JSON and SARIF reporters write them as described above. A field that does not apply to a change is `null`, but the key is always there. The fields are:

- `change`: the change code. It says what happened, such as `value.changed`.
- `impact`: who the change hurts first. It is `callers` (code that uses the symbol), `implementers` (code that implements or extends it) or `behavior` (code that still compiles but behaves differently).
- `package`: the package, crate, gem or assembly that was compared.
- `namespace`: the namespace of the symbol.
- `owner`: the class or type that holds the symbol.
- `kind`: the language's word for the symbol, such as `method` or `trait`.
- `name`: the name of the thing that changed.
- `parameter`: the parameter that changed, when one did.
- `modifier`: the modifier word that was added or removed, such as `final`.
- `before` and `after`: the old and new value, type or name, when the change has two.
- `file`, `line`, `side` and `precision` (`ir check` only): where the symbol is declared, the snapshot that is true of, `head` or `base`, and whether the location is the symbol's own (`exact`), its enclosing symbol's line (`enclosing`) or a file alone (`file`). `precision` is left out when there is no file, and `side` is not (see below).

The `rule` field is still the rule id, such as `CONSTANT_VALUE_CHANGED`. Rule ids did not change. The `message` field is a sentence built from these fields with fixed wording for each change code. A `check` finding also adds the path, and the policy line that would allow a dependency. `ir check` objects keep their `severity` and `message` fields as well.

The change codes are:

- `declaration`: `removed`, `renamed`, `added`, `deprecated`, `kind-changed`
- `parameter`: `added`, `variadic-added`, `removed`, `renamed`, `moved`, `made-required`, `type-changed`, `passing-changed`
- `return`: `type-changed`, `passing-changed`
- `function`: `type-changed`
- `type`: `changed`, `generics-changed`
- `value`: `changed`, `removed`
- `default`: `changed`
- `access`: `reduced`
- `modifier`: `added`, `removed`
- `parent`: `added`, `removed`, `changed`
- `member`: `requirement-added`, `added`, `uninherited`, `made-ambiguous`
- `error`: `added`, `removed`
- `abi`: `changed`
- `dependency`: `exposed`
- `internal`: `exposed`

Each code has a default impact, and a modifier word can set its own. Every code is written as `part.action`, for example `parameter.made-required`.

### Where findings are placed

Each finding is attached to a file, and to a line where the documentation gives one for the symbol or for a symbol that encloses it, so SARIF results and GitHub annotations land on the code. The `side` field of an `ir check` finding says which snapshot the `file` and `line` belong to: `head` (the new snapshot) or `base` (the old one). A finding with no file keeps its `side`, so a removed symbol can still be linked to the old commit; `side` is `null` only when neither snapshot declares the symbol. The `precision` field says how closely they point at the symbol: `exact`, `enclosing` or `file`, and it is left out when the finding has no file.

A symbol that the new snapshot declares is looked up there, with `side` set to `head`, even when the rule compared it with the old symbol, so a changed method gets the line it has now. A symbol that only the old snapshot declares, such as a removed method, is looked up in the old snapshot, with `side` set to `base`, and never in the new one. Within that snapshot the finding is placed in this order:

1. at the symbol's own file and line (`exact`);
2. at the symbol's own file and the line of the type that encloses it, when that type is declared in the same file, as for a rustdoc field or variant (`enclosing`); a module or package gives no line;
3. at the symbol's own file alone (`file`);
4. with no file of its own, at its nearest ancestor with a location: that file and line (`enclosing`), or the file alone when the ancestor has no line (`file`). A Python symbol takes only a class this way, never a module or package.

A symbol that the new snapshot declares and places nowhere is placed at its own location in the old snapshot, with `side` set to `base`. Failing all of this, the finding has no location.

A removed Swift operator overload is the exception to the first rule: the new snapshot declares the operator that the type inherits under the same name, and the finding is placed at the overload in the old snapshot, with `side` set to `base`.

A finding with `side` set to `base` names a file as it was in the old revision, so link it to the old commit. Give `--repo-files-base <list>` the file names of the old revision, in the same form as `--repo-files`, so that a file the new revision no longer has still matches. Without it the `--repo-files` list is used for both. A leak found by `check` is placed where the public symbol that exposes it is declared, or at that symbol's nearest ancestor with a location. Some documentation formats name a file but no line; such a finding is attached to the file only: SARIF gives the file without a `region`, and GitHub gets `file=` without `line=`.

For TypeScript and Rust, a declaration that the documentation lists under more than one path, such as a symbol an entry point re-exports, a property a subtype inherits, or a module another crate re-exports, is reported once: a finding with the same rule, message, name, file, line and side as an earlier one is left out, whatever path the message gives for the type that holds the declaration. A Rust item that a re-exported module declares in another crate of the workspace is placed in that crate's file.

For TypeScript, .NET, Go, Dart and Swift, a source link in the documentation of the form `…/blob/<ref>/<path>#L<line>` gives the path from the repository root, and breakdance reports that path. The ref must be a single segment (a commit, a tag or a branch without `/`), or a Go submodule tag such as `sub/v1.2.3`. Every other path is relative to the package that was documented. When that package is not at the root of the repository, give `--source-root <dir>` to `check` or `ir check`, and every reported path that does not already start with `<dir>` gets it in front, `/`-separated and without `./`, so it matches the repository root as GitHub and SARIF expect:

```bash
breakdance ir check old.db#1 new.db#2 --language go --source-root packages/client \
  --reporter github --reporter sarif:results.sarif
```

Most documentation tools write paths relative to a package, a module or a crate, not to the repository. Give `ir check` the file names of the repository with `--repo-files <list>`, a text file with one path from the repository root per line, such as the output of `git ls-files`. breakdance reads only these names, never the files. Each location then becomes a listed file, or none:

1. A path from a source link is kept when the list holds it exactly.
2. Any other path, with `--source-root` in front of it, keeps the listed files that end with it. One such file is the answer.
3. When several files end with it, breakdance keeps the one in a folder named after the crate or module of the symbol (Rust, Python), or after the package of the snapshot (every other language). A folder with the whole name wins over a folder with the last words of it, so the crate `dprint_plugin_mago` with `src/lib.rs` gives `src/mago/src/lib.rs`.
4. When there is still not exactly one file, the finding has no file and no line. It can then take the location of an ancestor, as described above.

```bash
git ls-files > files.txt
breakdance ir check old.db#1 new.db#1 --language rust --repo-files files.txt --reporter github
```

A DocFX "View Source" link names the file from the repository root, but a branch with slashes, such as `fix/x`, leaves part of its name in front of the path; with `--repo-files` that part is dropped when the rest is a listed file. phpDocumentor names each file from the folder it ran in, so a file is found by `--repo-files` as for the other languages. A .NET page without a "View Source" link and DocC output built without `--source-service` name no file at all, so their findings have none. dartdoc output without `linkToSource` names no file either, because a library page is not a file: a symbol that dartdoc documents without a source link has no file. A Python symbol that pdoc documents on a package page has no file for the same reason, since the package may re-export it from another file. A Go constant or variable, which pkgsite and gopages link no source for, has no line, since the pages give none. A gopages page that lists one file for its package puts the constant or variable in that file; otherwise it takes the only non-test `.go` file of its package folder in `--repo-files`, and has no file when the folder holds none or several.

GitHub shows an annotation inline only when its line is part of the pull request's diff. Every other annotation still appears in the summary of the check run, so a finding about a line the pull request did not touch, such as a removed method placed on its own line in the old revision, is listed there instead. The `github` and `sarif` reporters write the file and line as they are, whichever snapshot they belong to; read `side` from the JSON output to link a `base` finding to the old commit.

`--format text|json` still works as a deprecated alias: `text` means `console` and `json` means `json`. Use `--reporter` in new scripts. Giving both `--format` and `--reporter` is a usage error.

## Step 1: generate the tool output

Run everything through devbox (`devbox run -- <cmd>`) so tool versions are pinned. Paths
below assume this repository is checked out at `$SUPER_AST`. Sample outputs are in
`crates/breakdance/tests/fixtures/<language>/samples/`, and each language has a leak-demo package in
`crates/breakdance/tests/fixtures/<language>/leakdemo/`.

| Language | Tool | Needs as input | Input |
|---|---|---|---|
| Java | javadoc `-d` (HTML) | sources + dependency jars | HTML |
| .NET | DocFX `build` (`docfx`) | built DLLs (`dotnet build`) | HTML |
| PHP | phpDocumentor default HTML template | sources | HTML |
| Python | mkdocstrings-python pages, or pdoc 15 pages (`pdoc <package> -o <dir>`) | a mkdocs site with the Python handler, or an importable package | HTML |
| Ruby | YARD `doc` or RDoc 8 Aliki theme (`rdoc`) | sources | HTML |
| TypeScript | TypeDoc `--html` | sources + tsconfig | HTML |
| Go | pkgsite HTML (`golang.org/x/pkgsite` v0.7.0, pkg.go.dev layout), or gopages HTML (`github.com/johnstarich/go/gopages` v0.1.29) | module served locally, or a gopages output directory | HTML |
| Rust | HTML of stable `cargo doc` | a lib crate | HTML |
| Swift | DocC HTML pages, or the render JSON of a `.doccarchive` | a buildable SwiftPM package | HTML or JSON |
| Dart | `dart doc` | `dart pub get` done | HTML |

### Java
```bash
# project root; needs jdk in devbox. Put dependency jars on -cp when the sources use them.
devbox run -- javadoc -quiet -package -d html-out <sources>
breakdance import java html-out
```
The directory's class pages and `constant-values.html` are read, and `ext.html_omits` on each symbol lists
what the pages do not show (`@hidden`/`@internal` tags, annotations javadoc does not print,
`synchronized`/`native`, parameter annotations, an enum's sealed flag). Generated sources must already exist.

### .NET
```bash
# project root; the .NET SDK and docfx come from devbox
devbox run -- dotnet build src/<Project> -c Release -f <tfm> -o bin
# docfx.json: metadata from bin/<Assembly>.dll with includePrivateMembers and disableDefaultFilter
# (see crates/breakdance/tests/fixtures/dotnet/leakdemo/docfx.json); build writes one page per type to site/api
devbox run -- docfx docfx.json
breakdance import dotnet site/api
```
One run per target framework. Only the type pages are read; namespace pages, the table of contents and the
index are skipped. Visibility and EditorBrowsable filtering are applied by the adapter, which is why the
metadata run includes private members and disables DocFX's default filter. HTML has no enum member values;
they are recorded as `ext.value_unrendered` (see `crates/breakdance/src/languages/dotnet/mod.rs`).

### PHP
```bash
# phpDocumentor (phpDocumentor.phar) from the project root; the default template writes the HTML to out/
devbox run -- php phpDocumentor.phar -d src -t out
breakdance import php out/classes out/files
```
The class pages in `out/classes` and the file pages in `out/files` are the PHP input, and they are read
as written. phpDocumentor's index pages (the landing page, graphs, indices, namespaces, packages and reports)
describe no code and are skipped, so passing the whole `out` directory works too.

### Python
```bash
# upstream command, not run in this repo: build a mkdocs site that uses the mkdocstrings Python handler
mkdocs build
breakdance import python site

# pdoc 15, with the package installed or on PYTHONPATH
pdoc <package> -o <dir>
breakdance import python <dir>
```
Each input is an HTML page that mkdocstrings-python or pdoc 15 renders for each module. The generator is read from the page: pdoc's pages carry its `<meta name="generator" content="pdoc ...">` tag, and any other page is read as mkdocstrings-python's (see `crates/breakdance/src/languages/python/parser.rs`). Pages that hold no module object, such as the site index or pdoc's redirect at the root, are skipped. pdoc names no source file, so the file of a symbol comes from its module's path, and its line from the module source the page embeds (leave pdoc's source view on). mkdocstrings-python names the file and numbers the lines of each class's and function's source block when `show_source` is on and Pygments is installed (`pip install pygments`, which `mkdocs` and `mkdocstrings-python` alone do not pull in); a class attribute or property takes its line from its class's block, and a module variable has no line. A decorated function or class is on the line of its first decorator.

Two facts that neither tool prints in a signature are read from the source blocks the page embeds, so they need the source view on as well: a typed dictionary declared with `total=False` (every key is optional, so a key added to it is not reported) and, for pdoc, the `@abc.abstractmethod` decorator of a property. A class nested in another class is a member of it in both tools' output. A package that only re-exports an object another module defines is compared with what its page shows, and the defining module reports the object's own changes. Compatible changes along the classes a page documents are not reported: a parameter widened to `Any` or to a superclass, a return narrowed to a subclass (`int` to `bool`), and a base replaced by a subclass of it (`Exception` to `ValueError`), where the classes are builtin or documented on the pages.

### Ruby
```bash
# ruby in devbox; yard or rdoc in a project-local GEM_HOME
devbox run -- yard doc -o doc 'lib/**/*.rb' 'sig/**/*.rbs'
devbox run -- rdoc -o doc --visibility=private lib sig
breakdance import ruby doc --format html
```
The import reads the directory's pages with the reader their generator names: `yard doc`'s default template, or RDoc 8's Aliki theme (Darkfish is not read, as RDoc 9 removes it). YARD 0.9.40+ puts RBS types on the page when it reads `sig/*.rbs`. RDoc shows the first RBS overload of each method and attribute type. A method whose RDoc comment has a `call-seq` shows the call-seq lines in place of its name, so it is named from its anchor and takes its parameters from the `def` its source shows. RDoc's Aliki theme prints no value for a constant, so a constant whose value changed is not reported from RDoc output; YARD prints the value, and the change is reported from its output. Neither shows RBS-only overloads, and protected and private members appear only when the tool runs with its visibility flags (`--protected --private` for YARD, `--visibility=private` for RDoc). A protected member that is gone from the pages is reported as removed, since the pages cannot tell a removed member from one made private. A method that now comes from an included module (or an extended one, for a singleton method) is not reported as removed, and neither is an `attr_reader` replaced by a plain method or the other way round. A YARD sample is in `crates/breakdance/tests/fixtures/ruby/samples/yard-html`.

### TypeScript
```bash
# nodejs in devbox; npm install typedoc project-locally
devbox run -- npx typedoc --html out/typedoc --entryPoints src/index.ts --tsconfig tsconfig.json \
  --skipErrorChecking --excludeInternal false --excludePrivate false --excludeProtected false
breakdance import typescript out/typedoc --format html
```
The entry point must be inside the tsconfig `include`. One run per `package.json` export subpath.
`crates/breakdance/tests/fixtures/typescript/leakdemo/run-html.sh` runs this for the leak demo. HTML has no column numbers, and it
does not print a location for some interface and namespace pages, the value of a literal-typed property, or an
interface's call-signature location. The TypeDoc pin is the one in `crates/breakdance/tests/fixtures/typescript/leakdemo/lib/package.json`
(0.28.20); devbox does not pin npm packages.

### Go
```bash
# pkgsite into a project-local GOBIN (gitignored), from a devbox that has go
devbox run -- sh -c 'GOBIN="$PWD/.gobin" go install golang.org/x/pkgsite/cmd/pkgsite@v0.7.0'
devbox run -- .gobin/pkgsite -http=localhost:8087 /path/to/module &
curl "http://localhost:8087/<module path>" > pkg.html    # one page per package; repeat per package
breakdance import go pkg.html
```
Pages are the only input. pkgsite shows only exported API, so unexported types are not seen (see `crates/breakdance/src/languages/go/mod.rs`).

gopages writes the old godoc templates as static files. Point `breakdance import go` at its output directory and it reads each `pkg/<import path>/index.html` package page; directory listings, source pages and template assets are skipped. A command (`Command <binary>`) links none of its files, so its import path is not on the page and it is skipped.
The host GOOS/GOARCH decides what pkgsite sees; run once per target platform if the API differs.

A struct that gains an unexported field is not reported as no longer comparable. The page leaves unexported fields out and shows only a note that some exist, so it cannot say whether the new field is a map, a slice or a function, which is what stops `==` and use as a map key from compiling. An exported field of such a type is reported.

An interface that embeds an interface from another package, such as `io.ReadWriter`, shows only its name: the page does not list the methods of it. An interface that swaps one such embedded interface for another (`io.Reader` for `io.ReadWriter`) is reported as no longer extending the first, and the methods the second adds are not reported, because the pages cannot say what either contains. An embedded interface of the same module is read through its own page, and swapping it for the methods it has, or the other way round, is not reported.

### Rust
```bash
devbox run -- cargo doc --no-deps --lib
# output: target/doc/<crate>/   (add --features / --all-features / -p <crate> as needed)
breakdance import rust target/doc/<crate>/
```
Binary-only crates have no API, so there is nothing to document. Pass the directory, not `index.html`.
The HTML is read as stable `cargo doc` writes it; no nightly toolchain is needed.

### Swift
The input is DocC's output, read from one directory or from files (see `crates/breakdance/src/languages/swift/parser.rs`). Each input is read by the generator it names, and two forms are read. The rendered HTML pages: symbol pages are the ones with a `.topictitle` and an eyebrow such as `Instance Method`. The render JSON of a `.doccarchive`: each `data/documentation/**/*.json` file is one page, read from its metadata, declaration tokens and relationships; a directory input reads those `.json` files with the `.html` pages. A snapshot takes one form, so the two cannot be mixed. On the leak demo the archive and the rendered pages give the same symbols, and only the gap notes differ. The repo has no DocC HTML sample; the leak-demo snapshot is `crates/breakdance/tests/fixtures/swift/snapshots/leakdemo-swift.json`, and three render JSON pages are in `crates/breakdance/tests/fixtures/swift/samples/docc_archive`. The command that writes the pages is upstream's Swift-DocC tooling and is not run in this repo, so it is not given here.
```bash
breakdance import swift <docc-html-dir> -o swift.snapshot.json
breakdance import swift <Module>.doccarchive -o swift.snapshot.json
```

### Dart
```bash
devbox run -- bash -c 'cd <pkg_dir> && dart pub get && dart doc'
breakdance import dart <pkg_dir>/doc/api
```
Run `dart pub get` in the target package first. `dart doc` writes its HTML under `doc/api` by default, and
those pages are the input. A sample is in `crates/breakdance/tests/fixtures/dart/samples/leakdemo-html`.

## Step 2: import

```bash
breakdance import java html-out -o java.snapshot.json
breakdance check java.snapshot.json --policy policy.toml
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

**Known limits of the demo snapshots** (the leak-demo fixtures under `crates/breakdance/tests/fixtures`): TypeScript's unexported `Hidden` has no
symbol; rust's `doc(hidden)` is absent from the `cargo doc` HTML, and that HTML marks no item as private, so the
rust leak demo shows no leak; dotnet and swift plant a public type marked
internal because a true internal leak cannot compile. Types the extractor could not resolve are not
checked (origin `unknown`).

## Rule parity

A concept that breaks callers in one language is checked in every language where the construct exists. A
changed default, a removed parameter or a change of return reference is one concept, so each language that
has the construct gets a rule for it. `crates/breakdance/src/ir/rules/CATALOGUE.md` maps each concept to its rule id in each
language and lists the constructs that still have no rule. Each rule counts only API members: public
members, and protected members when the type can be subclassed. A private member is not API, so removing it
is not reported.

## False alarms

A false alarm is a change reported as breaking that does not break users. The goal is zero false alarms, because a tool that cries wolf teaches people to ignore it, and a real break then gets lost among the noise.

The rate is measured on the per-language benchmark cases under `crates/breakdance/tests/benchmarks/<lang>/`. Each case is an old and a new version of a package with a label saying whether the change is breaking, and each language is scored on the HTML input (`ir-html-results.tsv`). All ten languages, PHP included, have zero false alarms. The latest counts are in `crates/breakdance/tests/benchmarks/SNAPSHOT.md`.

When the tool and a label disagree, the disagreement is settled in one of three ways. (a) If the rule is wrong, fix the rule and add a test that fails without the fix. (b) If the label is wrong, relabel the case, and only with proof: a consumer that compiles against the old version and fails against the new. (c) If the fact that decides the case is not in the HTML at all, mark the case IMPOSSIBLE_HTML, and only with proof that the fact is absent from the page.

Some cases are IMPOSSIBLE_HTML: the fact that decides them is not in the HTML. Ten cases are in that group, each with its reason in `crates/breakdance/tests/benchmarks/SNAPSHOT.md`. Two examples: Go's `whole` depends on an unexported method, which pkgsite does not render, and Swift's `spm06_nonvended_target` depends on product membership, which lives only in `Package.swift`. For users, the practical advice is to document only the targets you ship, so that the HTML the tool reads contains only the API your consumers can actually use.

Python needs mkdocstrings `show_source` turned on. mkdocstrings-python 2.0.11 drops the `/` positional-only marker from headings, so the parser reads that marker from the source block, and the source block is only rendered when `show_source` is on.

## Known gaps shared by every language

- Behavioural changes behind an unchanged signature are invisible to any API tool.
- The public API can depend on build configuration (cargo features, Go build tags, `#if os`,
  target frameworks). Generate both versions with the same configuration.
- Types are mostly kept as written (`TypeRef.text`); structural comparison is the IR rules' job.
- Anything an adapter cannot map is listed in `Snapshot.unresolved` instead of being dropped.

## Layout

```
crates/breakdance/src/model/           shared snapshot schema
crates/breakdance/src/check/           policy, SQLite engine and report for `breakdance check`
crates/breakdance/src/ir/              normalised IR tables, the typed breakage rules and the `ir` command
crates/breakdance/src/reporters/       console, sarif, github and json reporters for the findings of `check` and `ir check`
crates/breakdance/src/store/           SQLite store of raw inputs and snapshot facts (`import --db`, `verify`)
crates/breakdance/src/adapters/        dispatch by language and input format (shared)
crates/breakdance/src/languages/<lang>/ HTML -> Snapshot, plus the language rules in crates/breakdance/src/languages/<lang>/rules/
crates/breakdance/tests/<lang>/       tests for the language
crates/breakdance/tests/fixtures/      leak-demo packages, snapshots and real tool output (samples/)
crates/breakdance/tests/benchmarks/   labels, cases and results for the comparison runs
```
