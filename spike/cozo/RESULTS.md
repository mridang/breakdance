# Cozo spike results

Engine: embedded runtime Datalog from the CozoDB family, in-memory storage only.

The run processes every `*.json` in `../data` (sorted by name), writes the full sorted row set of each query to `../out/cozo/<lang>.q<n>.tsv`, prints counts and the first five rows, then times the largest snapshot. Each of the ten row sets is byte-identical to `../out/reference/`, checked with `cmp`.

## Crate choice

Crate used: `cozo-ng` 0.13.2 (library name `cozo`), built with `default-features = false`. That leaves out RocksDB, sled, TiKV, and the `requests` and `graph-algo` features. The default features bundle SQLite C source, which the disabled defaults also remove. The release binary links only libiconv and libSystem (checked with `otool -L`).

Why this one: on 2026-11-24 the four candidates on crates.io were `cozo` 0.7.6 (last published 2023-12-11), `cozo-ng` 0.13.2 (2026-11-23), `retia` 0.2.1 (2026-10-08, a Rust-only fork that requires rustc 1.88), and `mnestic` 0.20.0 (2026-11-22, a fork tuned for agentic memory). `cozo-ng` is the most recent, and its in-memory engine (`DbInstance::new("mem", ...)`) is always compiled in. Only `cozo-ng` was built. `cozo`, `retia` and `mnestic` were not attempted, so this is not a build-cleanliness comparison across the four.

## Build and measurements

Toolchain: rustc and cargo 1.96.0 through devbox, release profile.

Timing on the largest snapshot, `dart.json` (669 KB): release build, five runs of file read, JSON parse, fact extraction, Cozo load, the prelude and the four queries. Minimum 489.76 ms, median 497.18 ms, maximum 517.67 ms. The smaller snapshots take 6 to 125 ms. The split between Rust-side work and Cozo was not profiled.

Compile time from clean (empty `target/`, release): 2 min 21 s wall. Release binary size: `spike-cozo` is 14,361,248 bytes against 431,184 bytes for a hello-world release binary, a delta of 13,930,064 bytes, about 13.3 MiB. Both figures are from the first round and were not re-measured.

Lines of query code: 17 non-comment lines in `queries.cozo`, which is about 26 lines including comments and section markers.

Runtime definition: the Datalog lives in `queries.cozo` and is read at startup. It is split on `%%` section markers and `---` statement separators. Editing the file changes the queries without recompiling. An edited file was not exercised during this spike.

## Results

Row counts per language and query:

| Language | Symbols | Q1 exposed_interfaces | Q2 internal_leaks | Q3 external_leaks | Q4 unknown_origin |
|---|---|---|---|---|---|
| java | 56 | 1 | 0 | 0 | 1 |
| go | 316 | 46 | 0 | 166 | 232 |
| php | 84 | 3 | 0 | 0 | 24 |
| dart | 517 | 0 | 0 | 0 | 298 |
| dotnet | 205 | 8 | 0 | 0 | 0 |
| python | 54 | 0 | 0 | 0 | 0 |
| ruby | 80 | 0 | 0 | 0 | 0 |
| rust | 36 | 1 | 0 | 0 | 26 |
| swift | 65 | 0 | 0 | 19 | 56 |
| typescript | 76 | 1 | 0 | 0 | 33 |

Cross-check: `../reference.py`, a stdlib Python implementation of SPEC.md with no SQL and no graph library, gives the same full row sets.

Q2 is zero for every snapshot, so agreement on Q2 is weak evidence. No public symbol reaches a non-public symbol in these dumps.

## Fixes in this round

1. Reach edges from a symbol to its public members were gated on the symbol being the target of some TypeRef. A public struct or class therefore did not reach the types in its members' signatures. The gate was removed, so every symbol reaches its public members (SPEC.md now says so). This was the whole cause of the missing rows. Re-running the reference with the old gate reproduces the first-round counts exactly: go Q3 131 and Q4 172 (against 166 and 232), and php Q4 15 (against 24).
2. `reach` for supertypes no longer depends on the same gate. Supertypes were already in `mentions`, so the change adds no rows there.
3. The engine now reads every snapshot in `../data`, not a fixed list, and writes the TSV files that the other engines diff against.

Q3 and Q4 print every text variant of a node. No node reached by Q3 or Q4 has two texts in the corpus, so the first-occurrence rule in SPEC.md does not change any row.

## Interpretation choices in the implementation

- Type arguments: each outer type node has an edge to each of its args (`tuse`), so a hidden type nested inside a public type is found. The spec's first edge is `mentions(symbol, typenode)`, and the spec says the outer type uses its args.
- Public set: `public(id)` is applied to every ancestor as well as the symbol. An ancestor marked `internal` disqualifies its children.
- Public members: every symbol reaches each of its public members (SPEC.md decision).
- Type parameters: only `bounds` are followed, as the spec names. `TypeParam::default` is not followed.
- Q1 uses `mentions`, which holds only top-level mentions and supertypes, so generic arguments are not direct mentions.

## Things that did not work the first time

- A single `run_script` call containing several `:create` statements created only the first relation, and the rest were reported as missing. Each DDL statement now runs in its own call.
- Stored relations need a leading `*` in cozo-ng 0.13 (`*sym[...]`). Without it the name is treated as an undefined rule.
- Rules do not persist across calls. The public set and the closure are therefore materialised once into stored relations (`pubset`, `reach_closure`) in the prelude, and each query reads them.

## Files

- `/Users/mridang/Junk/super-ast/spike/cozo/Cargo.toml`
- `/Users/mridang/Junk/super-ast/spike/cozo/src/main.rs`
- `/Users/mridang/Junk/super-ast/spike/cozo/queries.cozo`
- `/Users/mridang/Junk/super-ast/spike/cozo/devbox.json` (copied from the super-ast root)

`Cargo.lock`, `devbox.lock` and `target/` were generated by the build. `target/` is about 629 MB and should be git-ignored if this crate is committed.
