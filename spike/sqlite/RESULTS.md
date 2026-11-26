# Query-engine spike: SQLite results

Engine: SQLite via `rusqlite` 0.43.0 with the `bundled` feature (libsqlite3-sys 0.40.0, SQLite 3.54.1), in-memory database. Other crates: `serde_json` 1.0.154 (snapshot parsing) and `anyhow` 1.0.105. The crate declares its own empty `[workspace]` so it is not pulled into the parent `super-ast` workspace.

Run with `devbox run -- cargo run --release` from this directory. The run processes every `*.json` in `../data` (sorted by name), writes the full sorted row set of each query to `../out/sqlite/<lang>.q<n>.tsv`, prints counts and the first five rows, then times the largest snapshot. `--plan` prints `EXPLAIN QUERY PLAN` for each query, and `--data-dir <dir>` reads snapshots from another directory.

## Status

All ten snapshots (java, go, php, dart, dotnet, python, ruby, rust, swift, typescript), queries Q1 to Q4. The 40 TSV files are byte-identical to the output of `../reference.py` (`../out/reference/`), checked with `cmp`.

## Files

- `queries/schema.sql`: normalised tables (`symbol`, `node`, `mention`, `supertype`, `typearg`) with indexes, plus two derived tables (`public_sym`, `edge`).
- `queries/derive.sql`: recursive CTE for `public(id)` and the population of `edge` (mentions, supertypes, type args, symbol to public member). Runs once per load.
- `queries/views.sql`: `v_reach`, the reachability closure as a recursive CTE seeded from every public symbol.
- `queries/q1_exposed_interfaces.sql` to `queries/q4_unknown_origin.sql`: the four queries.
- `src/main.rs`: loads the snapshots with serde_json, writes the flattened facts, runs the four queries, writes the TSV files and prints the report.

The SQL is read from `queries/` at runtime on every run, so a query file can be edited without recompiling. The directory path is baked in at compile time (`CARGO_MANIFEST_DIR`), so the binary reads from this checkout.

## Row counts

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

Q2 is zero for every snapshot, so agreement on Q2 is weak evidence. No public symbol reaches a non-public symbol in these dumps. The synthetic check from the first round, which gave Q2 = 6, was not re-run.

## Fixes in this round

1. Coverage: the engine now reads every `*.json` in `../data`, sorted by name, instead of a fixed list of six languages. The six languages from the first round gave the same counts as before.
2. Reachability: the SQL already matched the reference reading of SPEC.md, including the new decisions (node identity, `type_param`, arguments not being direct mentions). No query or schema change was needed for the four added languages.
3. Output: the full row sets are written to `../out/sqlite/` so the engines can be diffed row by row, not only by count.

## Verification

- `../reference.py`, a stdlib Python implementation of SPEC.md with no SQL and no graph library, produces the row sets. This engine matches it byte for byte on all ten snapshots and all four queries.

## Timings and build

- Largest snapshot `dart.json` (669 KB, 517 symbols), release build, load plus all four queries, five runs: min 110.35 ms, median 112.28 ms, max 114.57 ms. This includes reading the SQL files and the JSON, building the tables and running the queries.
- Build and binary-size figures are from the first round and were not re-measured: clean release build 24.2 s wall (crates already downloaded), release binary delta over a hello-world about 2.17 MB, default profile, not stripped.
- Query code: Q1 to Q4 are 5, 4, 4 and 4 non-comment SQL lines. The shared closure is `derive.sql` (20 lines including comments) and `views.sql` (8 lines). `schema.sql` is 54 lines.

## Query plans (first round, unchanged SQL)

All four queries use the derived tables and indexes. Q1 scans `mention` once, then uses primary keys for `symbol` and `public_sym`. Q2, Q3 and Q4 scan `edge` once per seed, which is inherent to the query shape since every public symbol is a seed. Q3 and Q4 use `node_origin`. The indexes `mention_to`, `supertype_to` and `typearg_arg` are not used by these four plans; they are candidates for removal.

## Interpretation choices

1. Q1 "directly mentions" means a top-level mention: the symbol's own `ty`, parameter types, return type, throws, type-parameter bounds, or supertype. Generic arguments are not direct mentions.
2. Generic arguments are reached through the outer node: `typearg` edges run from the outer node to each argument, keyed by node identity (target id, or `ext:<text>`). This follows the spec's "the outer type uses it".
3. `type_params[].default` is not treated as a mention, because the spec lists bounds only.
4. A target with no symbol row is a node but not a hidden symbol. Rust has 13 such targets; the other snapshots have none.
5. Origin is one per node id. No node id has two origins in any of the ten snapshots.
6. Text is not unique per node id for targets. The node table keeps the text of the first occurrence in walk order (per symbol: `ty`, params, returns, throws, bounds, supertypes; outer before args). No reached Q3 or Q4 node has two texts in the corpus, so this choice does not change any row.
7. A parent missing from the snapshot would make its children non-public. No snapshot has a dangling parent.
