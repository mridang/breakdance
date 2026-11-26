# Ascent spike: results

This is the `ascent` engine for the query-engine spike in `spike/SPEC.md`. The crate is `spike-ascent` at `spike/ascent`. It reads every `*.json` in `spike/data` (sorted by name), which is the ten snapshots java, go, php, dart, dotnet, python, ruby, rust, swift and typescript, and writes the full sorted row sets to `spike/out/ascent/<lang>.q<n>.tsv`.

## Versions and build

- Engine: `ascent` 0.8.1 (Datalog as Rust macros). Also `serde_json` 1.0.154 and `anyhow` 1.0.105. No serde derive is used; the loader walks `serde_json::Value`.
- Toolchain: devbox `rustc@latest` / `cargo@latest` (dependencies resolved for Rust 1.98.1). Command: `devbox run -- cargo run --release`.
- Lines of query code: the `ascent! { ... }` block is about 50 lines including relation declarations and comments. It holds 15 rules. Four small guard functions (`is_public_vis`, `is_interface_kind`, `is_external`, `is_unknown`) sit beside it.
- Compile time from clean: 48 s wall for `cargo clean` followed by `cargo build --release`, dependencies included. One measurement from the first round, not re-measured.
- Release binary size (first round, not re-measured): `spike-ascent` is 787,408 bytes unstripped against 488,912 bytes for a `println!` hello-world built with the same devbox toolchain, a delta of 298,496 bytes. Stripped, the figures are 593,328 and 374,144 bytes, a delta of 219,184 bytes.

## Rules are compile time

Ascent rules are compile time. The `ascent!` macro expands the rule text into ordinary Rust code when the crate is compiled. Changing or adding a rule means editing the source and rebuilding. Nothing in the `ascent` crate parses rule text at run time.

Runtime loading of rules is not supported by `ascent` 0.8.1. Three options exist. (1) A separate crate, `ascent-interpreter` 0.2.1-alpha.1 (MIT OR Apache-2.0, described on crates.io as "Interpreter and JIT for Ascent Datalog programs"), appears to provide run-time evaluation of Ascent programs. It was found through `cargo search` and `cargo info` only; it was not added to this spike and its behaviour is not measured here. (2) Generate Rust source from the query text and compile it, which recompiles per query. (3) Write the queries by hand in Rust, which is what this spike does.

## Results

Row counts per language and query. Symbol counts are the number of snapshot symbols. Each count matches `spike/out/reference/` row for row.

| Language | Symbols | Q1 exposed_interfaces | Q2 internal_leaks | Q3 external_leaks | Q4 unknown_origin |
| --- | ---: | ---: | ---: | ---: | ---: |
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

Timing on the largest snapshot by file size, which is `dart.json` (669 KB). The time covers reading the file, parsing it, interning, running the ascent program, and extracting and sorting the rows, in a release build. Five runs gave a minimum of 7.05 ms, a median of 7.45 ms, and a maximum of 7.98 ms. Process start-up is excluded.

Q2 is zero in every snapshot, so agreement on Q2 is weak evidence. No public symbol reaches a non-public declared symbol in these dumps.

## Fixes in this round

1. The loader rejected the `type_param` origin, so a snapshot with a generic parameter could not be read. `type_param` is now a variant. The rules only match `external` and `unknown`, so type parameters are excluded from Q3 and Q4 and still count as nodes for reachability.
2. Generic arguments were stored as `mentions`, which made them direct mentions and so counted them for Q1. They now live in an `arg` relation that feeds reachability only. A variant that counts arguments as mentions gives the same Q1 counts on this corpus, so this fix is latent here; it matters for any snapshot where an interface appears only as a generic argument of a public symbol's own type.
3. External nodes were keyed by (text, origin). They are now keyed by text, as SPEC.md says. No snapshot gives one text two origins, so no row changes.
4. Q3 and Q4 emitted one row per occurrence text of a node. Each node now records its origin and text once, at first occurrence. No reached node has two texts in the corpus, so no row changes.

Counts before these fixes already agreed with the SQLite engine for the six original languages; the fixes bring the four added languages in line and make the rules follow the spec's wording.

## Interpretation choices

- Type nodes: a TypeRef with `target` is the node of that symbol id. Otherwise the node is `ext:<text>`. Origin and the first-occurrence text are recorded once per node.
- Generic arguments: the outer node reaches each argument through the `arg` relation. They are not direct mentions, so Q1 does not count them.
- Supertypes add both a `mentions` edge and a `supertype` edge, as the spec says. `type_params[].default` is not read, since the spec lists only bounds.
- Reach edges from every symbol to its public members, not only from symbols that some TypeRef targets. A public class therefore reaches its members' signatures.
- `public` is recursive: a symbol is public when its own visibility is public or protected, `internal` is false, and its parent (if any) is public. A parent id that is not declared in the snapshot makes the child non-public. No snapshot has one.
- Q2 rows come only from declared symbols. A target that names a symbol outside the dump (Rust has 13) is a node with no visibility, so it is never a hidden symbol.
- Loader and ids: strings are interned to `u32` before ascent runs, so the rules join integers. Text appears only in the `node_origin` column of Q3 and Q4 output. This interning is ordinary Rust outside the rules.

## Did not work

Nothing failed to compile in this round. The release build printed no warnings.
