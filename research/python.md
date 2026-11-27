# Python: public API JSON via Griffe

Verdict: usable with a thin adapter. Griffe's JSON is rich and accurate for signatures but needs the Rust side to compute
public/private visibility, resolve alias re-exports and walk inheritance itself. No custom emitter required for the
sample; one is advisable only if overloads / inherited members must be in the JSON.

## Tool
- griffe 2.4.1 (griffecli 2.4.1, griffelib 2.4.1), pdoc 16.0.0 also installed (not evaluated further).
- devbox packages: `python@3.13`. Python deps in a venv under `.devbox/venv` (`pip install griffe`).
- Input: the package source directory (static analysis, no import, no deps needed). Sample repo: zitadel/client-python, package `zitadel_client`.

## Commands
    devbox run -- python -m venv .devbox/venv && .devbox/venv/bin/pip install griffe
    cd <repo> && devbox run -- ../.devbox/venv/bin/griffe dump -s . zitadel_client -o griffe.json

Output: one JSON file, `{ "<package>": <module object> }`. Full size for the sample: 22 MB (21 MB indented-free; 13k aliases,
5.9k attributes, 1.4k classes, 1.4k modules, 969 functions). Sample trimmed (structure unmodified, members subsetted):
`languages/python/fixtures/samples/zitadel_client.griffe.sample.json` (47 KB). `-s` is the search path (source root). `-f` full-dump flag not needed;
by default docstrings are dumped (use `-d`/`--docstyle` to parse sections).

## Field inventory (verified on sample + a synthetic package)
Common: `kind` (module|class|function|attribute|alias), `name`, `lineno`, `endlineno`, `analysis` ("static"), `runtime`, `labels`, `docstring{value,lineno,endlineno}`.
- module: `members{}`, `exports` (the `__all__` list, or null), `imports{local->full path}`, `filepath`.
- class: `bases[]` (expression trees, `{cls:ExprName,name,member}`), `decorators[]`, `members{}`, `labels` (e.g. dataclass).
- function/method: `parameters[]` each `{name, kind, annotation, default}`; kinds are exact: `positional-only`, `positional or keyword`,
  `variadic positional`, `keyword-only`, `variadic keyword`. Defaults are source strings. `returns` (annotation expr), `decorators[]`,
  `labels` (async, classmethod, staticmethod, property, abstractmethod).
- attribute: `annotation`, `value` (source string), `labels` (class-attribute, instance-attribute, module-attribute).
- alias (imports / re-exports): `target_path` (fully-qualified), `inherited`.
- Annotations are structured expression trees (ExprName, ExprSubscript, ExprCall ...), not strings; a Rust side needs a small printer.
- Deprecation: `@warnings.deprecated("...")` appears only as a raw decorator (ExprCall); no `deprecated` field was emitted. `@deprecated` docstring sections only with docstring parsing.

## Public vs private
Not in the JSON. Griffe's `is_public` is a runtime property, not serialised. Rust must derive it: `exports` (`__all__`) when present,
else name not starting with `_`, and alias handling (imported names are aliases, public only if in `__all__` or explicitly re-exported
`import x as x` / `from m import x as x`). In the sample `zitadel_client/__init__` has 1403 exports and 13k aliases.

## Missing / lossy
- Overloads: `@overload` stubs: the dumped function `f` had no `overloads` key and the stubs collapsed into one entry (verified synthetically). Lossy: overload sets are not detectable from the JSON.
- Inherited members not materialised (no `inherited_members`); Rust must walk `bases` + resolve aliases. Bases from other packages are unresolved names.
- Re-exports exist only as aliases with `target_path`; chains must be resolved by Rust; alias members of the target are not duplicated.
- Public visibility not computed (see above). Dynamic attributes (setattr, `__getattr__`), runtime-generated members, metaclass magic, conditional definitions: not seen.
- Unannotated code: annotation/returns are null; no inference.
- Defaults and values are source text, not evaluated; `Final`/type aliases show as plain attributes.
- Decorators are raw expressions; effects (e.g. `@property` setter, `functools.wraps`) only partly reflected via labels.
- Pydantic/dataclass-generated `__init__` signatures are not synthesised (only `dataclass` label); pydantic fields appear as annotated attributes.
- Dump is large (22 MB for 1.4k classes); fine for a Rust reader but wasteful. `griffe check` compares two versions itself (reports breakages) but needs git/refs and spawns Python, so not usable in the Rust-only model; only the JSON is consumed.

## Format stability
Griffe documents the JSON schema as versioned by Griffe release (2.x here); field names stable across 1.x. Pin the version in devbox/venv and record it next to the JSON.
Alternatives: pdoc `--json` is not an API model (renders HTML/docs); sphinx-autodoc requires imports and has no structured JSON. Griffe is clearly the best fit.
