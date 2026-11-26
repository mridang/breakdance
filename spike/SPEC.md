# Query-engine spike: spec

Input: `spike/data/<lang>.json`, snapshots of `super_ast::model::Snapshot` (see `src/model.rs`).
Languages: java, go, php, dart, dotnet, python (more later). Load snapshots with plain
serde_json (your own structs or `serde_json::Value`); do not depend on the main crate.

## Facts to derive from a snapshot

- `symbol(id, kind, visibility, internal)`; `parent(child, parent)` from `Symbol.parent`.
- Type nodes: a `TypeRef` becomes a node. If `target` is set the node is that symbol id. Otherwise it is
  `ext:<text>` carrying the TypeRef `origin` (`internal|external|builtin|unknown`).
  Recurse into `args` (each arg is also a node, and the outer type uses it).
- `mentions(symbol, typenode)`: from `Symbol.ty`, every `Signature.params[].ty`, `Signature.returns`,
  `Signature.throws`, `type_params[].bounds`, and `supertypes[].ty` (supertypes also give `supertype(symbol, typenode)`).
- `public(id)`: visibility is `public` or `protected`, AND every ancestor via `parent` is public/protected,
  AND `internal` is false.

## Decisions added after the first spike round

- Row unit: Q2/Q3/Q4 count one row per (public_symbol, type node). A type node with a `target` is identified by that
  symbol id; without a target it is identified by its exact `text`. Spellings such as `X`, `X?`, `*X` are different
  nodes unless they share a `target`. Display the text of the first occurrence in snapshot order.
- `origin` has a fifth value `type_param`: a generic parameter in scope. Such nodes are not leaks: Q3 and Q4
  must exclude them (they still count as nodes for reachability).
- `Origin::Internal` with no `target` means "own package, but not in this dump". Treat as a node, never a leak.
- A `target` that has no symbol row in the dump (Rust has 13) is a node, never a hidden symbol: Q2 needs a symbol row.
- Reach edges also include `outer -> arg` for every generic argument, because "the outer type uses it". Q1 uses only the
  top-level mentions (`ty`, params, returns, throws, bounds, supertypes), never generic arguments.
- Edge 2 applies to every symbol, not only to a symbol that some TypeRef targets: a public class exposes its public
  members, so it reaches their signatures. Without this, the class's row misses leaks that its members expose.
- Walk order for "first occurrence": symbols in snapshot order; per symbol `ty`, params, returns, throws, bounds,
  supertypes; an outer type before its arguments. No corpus snapshot has two texts reached in Q3/Q4, so this is a tie-break only.

## Reachability (the API surface graph)

Edges `reach(a, b)`:
1. `mentions(a, b)`.
2. For every symbol `a` (see the decision above): `supertype(a, b)` and every `public` member `m` with `parent(m, a)`.
Seeds: all `public` symbols. Compute the transitive closure `reaches(seed, node)`.

## Queries (all engines must return identical row sets per language)

- Q1 `exposed_interfaces`: rows `(interface_symbol, user_symbol)` where `interface_symbol` is public with
  kind in {interface, protocol, trait} and `user_symbol` is a public symbol that directly mentions it.
- Q2 `internal_leaks`: rows `(public_symbol, hidden_symbol)` where `public_symbol` reaches a symbol that is not
  public (visibility internal/private, or `internal=true`, or an ancestor is not public).
- Q3 `external_leaks`: rows `(public_symbol, external_type_text)` where `public_symbol` reaches a type node whose
  origin is `external`.
- Q4 `unknown_origin`: rows `(public_symbol, type_text)` reaching a node with origin `unknown`. Count only is fine.

Report per language and per query the row count, and print the first 5 rows sorted by (a, b).
Also report: wall time of load+query on the largest snapshot (go.json or dart.json), release build; lines of query code;
whether a query can be defined at runtime from a text string (not recompiling); crate/version used; compile time from clean;
release binary size delta over a hello-world; anything that did not work.
Write results to `spike/<engine>/RESULTS.md`.
