# Rust: public API JSON via rustdoc JSON

Sample: peepee is a binary-only crate (crates/peepee/src/main.rs, no lib.rs), so a tiny lib crate `sample_api` was written to exercise the API surface (source: languages/rust/fixtures/samples/lib.rs.source). Output: languages/rust/fixtures/samples/sample_api.json (186 KB, untrimmed).

## Tool and versions
- `cargo rustdoc` / `rustdoc --output-format json` (unstable, nightly-only flag `-Z unstable-options`).
- Repo pin (rust-toolchain.toml): 1.95.0 stable, via devbox `rustup@1.27.1`. On the pinned stable the command FAILS: `error: 1 nightly option were parsed`.
- `RUSTC_BOOTSTRAP=1 cargo rustdoc ...` on the pinned stable 1.95.0 works (verified, produces JSON). Unsupported escape hatch, but fine in a generation step; format_version then follows the stable rustdoc, which is older than nightly's.
- Nightly through devbox works: `devbox run -- rustup toolchain install nightly --profile minimal` (RUSTUP_HOME is inside the project, no global state), then `cargo +nightly rustdoc`. Tested with rustc 1.102.0-nightly (2026-11-23).
- Output `format_version`: 61 (nightly 2026-11-23). Matching Rust crate: `rustdoc-types = "0.61.0"` (crates.io, 2026-07-29). Rule: crate version 0.N.x matches FORMAT_VERSION N (in rust-lang/rust src/rustdoc-json-types/lib.rs). Stable 1.95's format_version was not recorded here (the file was overwritten by the nightly run); check the field and pick the matching rustdoc-types.

## Commands (devbox packages: rustup@1.27.1; the sample used the repo devbox.json unchanged)
```
devbox run -- cargo +nightly rustdoc --lib -- -Z unstable-options --output-format json
# or on the pinned stable
RUSTC_BOOTSTRAP=1 devbox run -- cargo rustdoc --lib -- -Z unstable-options --output-format json
```
- Input: lib target (`--lib`; for a workspace add `-p <crate>`), `--features extra` / `--all-features` selects cfg (items behind an unselected feature are absent; `extra_only` was missing without the feature), target = host triple by default (`--target` to change; the doc is per-target, cfg(target_os) items vary).
- Optional `--document-private-items` sets `includes_private: true` (not needed; visibility is still recorded).
- Output: `target/doc/<crate_name_with_underscores>.json`, one JSON object, no stdout.
- Warm build time about 1.5 s for the sample; it compiles dependencies' metadata too (full dep build for real crates).

## Inventory
Top-level keys: root, crate_version, includes_private, index, paths, external_crates, target, format_version.
- `index`: id -> Item {id, crate_id, name, span (file/line), visibility, docs, links, attrs, deprecation, stability, const_stability, inner}. `inner` is a single-key tagged enum: module, struct, struct_field, enum, variant, union, function, trait, trait_alias, impl, type_alias, constant, static, macro, proc_macro, use, assoc_const, assoc_type, primitive, extern_crate.
- `root`: crate module id; `module.items` lists children (including `use` items and glob re-exports).
- `paths`: id -> {crate_id, path[], kind} for everything referenced, including std/core items (933 entries for 147 local items; mostly std noise). `external_crates`: crate_id -> name and html_root_url, plus absolute local `.rmeta` paths (machine specific, strip them).
- Visibility: `"public" | "default" | "crate" | {"restricted": {...}}`. Trait items and enum variants are "default" (inherit). Private items are stripped from index unless --document-private-items (pub(crate) field `y` was dropped; `has_stripped_fields: true` marks it).
- Generics: `params[{name, kind: type{bounds, default, is_synthetic} | lifetime{outlives} | const{type, default}}]`, `where_predicates[bound_predicate | lifetime_predicate | eq_predicate]`. Bounds, defaults (`T: Copy = f64`), HRTB `generic_params`, `modifier` (none/maybe/maybe_const) present.
- Functions: `sig.inputs [(name,type)]`, `output`, `header {is_const,is_unsafe,is_async,abi}`, `has_body`. Types: primitive, generic, resolved_path (path+id+args), borrowed_ref (lifetime, mutability), array/slice/tuple, impl_trait, dyn_trait, function_pointer, qualified_path, raw_pointer.
- Structs: `kind` unit | tuple [field ids, null for stripped private] | plain {fields, has_stripped_fields}. Enums: variants (plain/tuple/struct with discriminant). Unions supported.
- Impl blocks: each `impl` item has trait, for, generics, items, `is_negative`, `is_synthetic` (auto traits: Send/Sync/Unpin/Freeze, etc.), `blanket_impl` (from `impl<T> Trait for T`), provided_trait_methods. A struct's `impls` list ids (Point got 23 impls; 89 of 147 index items are impls, mostly auto/blanket noise to filter with is_synthetic / blanket_impl != null). Derives appear as normal trait impls (Debug, Clone, PartialEq).
- Trait items: `items` ids (assoc_type, assoc_const with default `value`, functions with `has_body` for default methods), supertrait `bounds`, `is_auto`, `is_unsafe`, `is_dyn_compatible`, `implementations`.
- Re-exports: `use` items {source, name, id, is_glob}; both `pub use shapes::Point as P` (renamed alias to id 4) and `pub use shapes::*` (glob, id points at the module) appear. Consumers must resolve globs themselves to get the effective public path set.
- `#[doc(hidden)]`: the item is REMOVED from the index (hidden() absent). No marker retained.
- `#[non_exhaustive]`: `attrs: ["non_exhaustive"]` on enum/struct/variant.
- Deprecation: `deprecation {since, note}` (structured). `stability`/`const_stability` for unstable items.
- attrs: strings for simple ones (`non_exhaustive`, `macro_export`) and structured objects (`{"repr": {kind, align, packed, int}}`); other attributes (must_use, no_mangle, etc.) were not exercised in the sample, unverified; derives are NOT attrs.
- Consts/statics: `constant {type, const{expr,value,is_literal}}` (value evaluated: `10u32`), `static {type, is_mutable, expr}`. Assoc consts have `value`.
- Macros: `macro_rules!` with `#[macro_export]` appear as `inner.macro` with a text rendering of the matcher (`($x:expr) => { ... }`); bodies elided, arms preserved only as text. Items produced by macro expansion are indexed as normal items (`from_macro` appears, no marker of macro origin). Non-exported macros are absent. Proc macros appear as `proc_macro` (kind derive/attr/bang) with helper attrs.

## Missing or lossy
- doc(hidden) items are dropped entirely (cannot detect an item going hidden vs removed). Private-in-public types (`leaks() -> private::Hidden`): Hidden is indexed with visibility "public" although unreachable by path (the `paths` entry decides reachability).
- Reachability/effective public path is not given: the module tree plus `use` items (including globs and renames) must be resolved by the adapter, and the same item can have several public paths.
- Auto-trait and blanket impls flood the index; no `Send/Sync` leakage analysis (auto-trait impls are listed only as synthetic impls, conditionals in their where-clauses).
- Cfg: only the selected features/target are visible; no cfg metadata, so a feature-gated item can't be compared across feature sets without separate runs.
- Function bodies not present; `const fn` and async are recorded in header, but `async` return type is the desugared nothing (output stays `Result`, not `impl Future`).
- Private fields hidden: only `has_stripped_fields` bool; for tuple structs the private position is `null`. Adding private fields (breaking for struct literals only if exhaustive) is partially visible.
- Spans are file/line only; docs text is included and large (drop it).
- Item ids are crate-local and unstable between runs; diff must key by path.
- Machine-specific absolute paths in `external_crates[*].path`; `target.target_features` list is large and irrelevant.
- Trait-object lifetime defaults, drop-check, variance, layout (size/align) and semver-relevant `Sized`/auto-trait changes are not exposed.
- Unsafe/ABI recorded; `#[must_use]`, `#[track_caller]` only if present in attrs (not verified individually).

## Stability
- JSON is explicitly unstable: `format_version` increments (about once or twice a month) on breaking changes; the `rustdoc-types` crate is released per format version, so the adapter must pin one version and reject files with a different `format_version` (or support a window). Nightly-only (or RUSTC_BOOTSTRAP) generation. cargo-semver-checks relies on the same output and bumps in lockstep.

## Verdict
Good fit: complete typed public API (generics, where-clauses, traits, impls, re-exports, deprecation, non_exhaustive, repr). Requires a nightly (or RUSTC_BOOTSTRAP=1) generation step and a pinned `rustdoc-types = "0.61"` in the adapter, plus work to flatten public paths over `use`/glob items and filter synthetic/blanket impls. Gaps: doc(hidden) erasure, no cfg info, id instability.
