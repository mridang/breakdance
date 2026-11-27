# Go public-API extraction

Verdict: write a small go/packages + go/types + go/doc program (languages/go/code/extractor/main.go, ~270 lines). Works, fast (17s incl. module download for 107 pkgs), emits full type information. Recommended.

## Tool
- Go 1.27.1 (devbox `go@latest`), golang.org/x/tools v0.53.0 (go/packages). Needs a build-capable toolchain and network/module cache for the target's deps (type-checking loads deps).
- Sample: zitadel-go v3, `./pkg/...` = 107 packages, mostly generated protobuf/gRPC (3639 types, 193 funcs).

## Reproduce
devbox.json: `{"packages":["go@latest"],"shell":{"init_hook":["export GOPATH=$PWD/.gopath GOBIN=$PWD/.gobin"]}}`
```
cd languages/go/code/extractor
devbox run -- sh -c 'go build -o ../../.gobin/apijson .'
cd <target module>   # must be a module root with go.mod
devbox run -- sh -c 'apijson [-tags a,b] ./pkg/... > api.json'   # stdout = JSON, warnings on stderr
```
Verified ran: output 12,135,900 bytes (full), 107 packages. Sample trimmed to 12 whole packages (120 KB; structure unmodified) at languages/go/fixtures/samples/zitadel-go-subset.json. Full size 12 MB indented (generated pb code dominates).

## Output format
`{module, goos, goarch, tags, packages:[{importPath,name,doc,types[],funcs[],values[]}]}`, sorted by name.
- type: name, kind (struct|interface|alias|defined), typeParams[{name,type=constraint}], underlying (for defined non-struct/iface, e.g. `[]string`, `func(...)`), aliasOf, fields[{name,type,tag,embedded}] (exported only), embeds[] (embedded interfaces / constraint unions), interfaceMethods[func], methods[func] (full method set of *T, includes promoted from embedded fields, exported only), deprecated, doc.
- func: name, recv (type string; for interface methods it is the verbose interface string), ptrRecv, sig{typeParams, params[{name,type}], results[{name,type}], variadic}, deprecated, doc. Variadic last param type shows as `[]T`.
- value: name, kind const|var, type, value (const exact string; vars none), deprecated, doc. Typed enum consts (iota) get resolved values.
- Types fully package-qualified (`net/http.ResponseWriter`), so cross-package renames are visible.

## Scope handling
- `internal/` packages and `package main` skipped by path. Exported types reachable only via internal packages appear by qualified name in signatures but their definitions are not emitted (lossy: a break in them is invisible).
- Unexported fields and methods dropped; unexported-but-reachable types (returned from exported funcs) are not emitted, only referenced by name.
- Build tags/GOOS/GOARCH: go/packages uses the host GOOS/GOARCH and `-tags`; files excluded by constraints are absent. Run per target (GOOS=windows etc.) and merge to cover platform API; the emitter records goos/goarch/tags in output (shows `host` if env unset). zitadel-go has no constraints so the result was identical across GOOS/tags (tested).

## Alternatives
- `go doc -all`: text only, no types of fields/tags, no JSON; worse.
- x/exp/apidiff: compares via export data (go/types objects) and classifies compatible/incompatible changes itself; no serialisable API model, and it needs both versions loaded in one Go process. Its rules (e.g. adding method to interface is breaking) are useful reference for the Rust diff logic but not a data source.
- gorelease (x/exp/cmd/gorelease): wraps apidiff + module/semver checks; prints text report, no JSON; spawns go commands. Not usable as input.
- `go list -json`: only package metadata, no declarations.

## Missing / lossy
- Struct field docs, per-const-group docs and iota expressions (value resolved, expression not); var initial values.
- Unexported-embedded struct promoted fields are not flattened (fields list only direct exported fields; embedded unexported struct's exported fields not shown, though promoted methods are).
- Promoted methods are not flagged as promoted; interface method `recv` string is verbose noise.
- No source positions/files, no build-constraint per decl, no generated-file marker, no go.mod version/deps, no module-level `retract`.
- Deprecation = a "Deprecated:" paragraph in doc; extracted only for types, funcs, values (not fields/methods-of-interface).
- Type-parameter constraints given as strings (`~int | ~string`), not structured. Struct tags raw string.
- Alias of generic / type-set details stringly typed; method sets of interface types not expanded for embedded interfaces (embeds list only).
- Load errors (missing deps) only warn on stderr; partial output possible.
