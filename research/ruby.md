# Ruby public-API extraction

Sample repo: zitadel/client-ruby (1430 lib files, 1394 sig/*.rbs files, Steep + RBS; no Sorbet/Tapioca).

## Verdict
Needs a custom emitter (small, written, verified). Neither YARD nor RBS emits usable JSON natively.
- `yard doc` produces HTML; `yard server`/`yard list`/`yardoc` give only a Marshal registry (`.yardoc`) - no JSON. A ~100-line Ruby script over `YARD::Registry` emits JSON.
- `rbs prototype`/`rbs parse` print RBS text or only validate; no JSON. RBS gives the types, parsed via `RBS::Parser` in the same script.
- YARD gives structure/visibility/params/docs but types only from `@param/@return` comments. RBS gives real types and signatures. Emit both; the Rust adapter merges them (RBS is the authority when sig/ exists).

## Tools and versions
Ruby 3.4.9, yard 0.9.45, rbs 4.2.0. devbox packages: `ruby@3.4`, `git@latest`. Gems are installed project-local with `GEM_HOME=$PWD/.gems`.
(The repo's own devbox pins ruby@4.0; the emitter was only tested on 3.4. yard/rbs need a gem install or a Gemfile entry in the user's normal toolchain.)

## Reproduce
```
devbox.json: {"packages":["ruby@3.4","git@latest"],"env":{"GEM_HOME":"$PWD/.gems","GEM_PATH":"$PWD/.gems"}}
devbox run -- gem install --no-document yard rbs
devbox run -- ruby languages/ruby/code/extractor/emit.rb <project_root> <out.json> [lib_glob=lib/**/*.rb] [sig_dir=sig]
```
Input: `lib/**/*.rb` (parsed statically, never loaded or run) and optional `sig/**/*.rbs`. Needs UTF-8 default encoding (the script forces it).
Output: one JSON file `{format_version, yard_version, rbs_version, yard:[...], rbs:[...]}`. Full output for the sample: 6.2 MB (1437 yard objects, 8708 rbs decls, 0 parse errors after the UTF-8 fix). The sample at `languages/ruby/fixtures/samples/api.json` is a filtered subset (87 KB) of whole, unmodified entries (note at `_sample_note`); `languages/ruby/code/extractor/trim_sample.rb` made it.
Warnings from YARD (e.g. unknown @param name) go to stderr; they do not fail the run.

## Field inventory
`yard[]` (one per module/class): kind, path (fully qualified), file, line, superclass, includes (`instance_mixins`), extends (`class_mixins`), prepends, docstring, tags[{tag,name,types,text}], constants[{name,value (source text),visibility,docstring}], attributes[{scope,name,read,write}] (from attr_reader/writer/accessor), methods[].
`methods[]`: name, scope (instance/class), visibility (public/protected/private, honours `private`, `private :x`, `private_class_method`, `module_function` as YARD models them), path (`Cls#m` / `Cls.m`), file, line, params[{name,default}] with the YARD spelling of the kind: `x`, `x:` (required keyword), `*rest`, `**opts`, `&blk`; default is the source text, null if required; explicit, dynamic, alias_of, attr, deprecated (from `@deprecated` tag), docstring, tags (@param/@return/@raise/@deprecated with types).
`rbs[]`: kind (class/module/interface/constant/type_alias), name, file, superclass, type_params, members[]. Members: method (name, kind instance/singleton, visibility, overloads as RBS method-type strings, deprecated via annotation), include/extend/prepend, attr_reader/attr_writer/attr_accessor with type and visibility, alias. Types are strings (e.g. `(?::Zitadel::Client::ApiClient? api_client, ...) -> void`), parameter optionality/keywords/splat are inside the string and the adapter must parse it (or the emitter must be extended to emit `RBS::MethodType` structure).

## Missing or lossy
- Metaprogramming: `define_method`, `class_eval`, `send`, `Struct.new`, `delegate`, DSLs (Rails-style) are invisible or only partly seen by YARD (needs `@!method` / `@!attribute` directives). `method_missing`/`respond_to_missing?` surface as ordinary methods; the dynamic API is not known.
- YARD `dynamic` was true for all methods in the sample and is not a reliable signal. `docstring` was empty for generated methods whose comment block is separated by a blank line (e.g. "Deprecated: ..." prose in the SDK was not captured as a docstring and `@deprecated` is the only machine signal), so prose deprecations are missed.
- Types in YARD are free-form comments and unchecked; untyped code has none. Without sig/, RBS must come from `rbs prototype rb` (inferred, mostly `untyped`) - not tested, and it would be low value.
- Visibility changes by `private :x` after definition work in YARD; `Module#private` with runtime computed names, `public_send` or `refine` do not. `@api private` / `:nodoc:` are not treated as non-public: the adapter must decide (the sample marks modules `:nodoc:`).
- Reopened classes/monkey patches in other files merge into one YARD object; `file` shows only the first definition. RBS can also reopen the same class (multiple entries per name; the adapter must merge).
- Constants: YARD value is raw source text; RBS has the type. Constant visibility (`private_constant`) is reported by YARD only when statically declared.
- Default values are source text, not evaluated; renaming a default expression counts as a change unless normalised.
- Method order and positional/keyword kind exist, but RBS `overloads` hold the types as strings only.
- sig/ for the sample also contains non-public types (spec, test, vendor); filter by path/namespace.
- Gems with C extensions or no lib/ source: not covered.

## Format stability
This JSON format is ours (`format_version: 1`), so stable as we control it. Underlying risk: YARD and RBS Ruby APIs change between versions (rbs 4.x differs from 3.x; the emitter used `RBS::Parser.parse_signature` returning 3 values, which is rbs 4 style, and `YARD::CodeObjects::NamespaceObject#constants(inherited:)` which differs from older yard). Pin both gems. Output order follows source order; ensure the Rust side sorts by name before comparing.
