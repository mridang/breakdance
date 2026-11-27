# PHP public-API extraction (validated on zitadel/client-php, 1467 symbols: 1281 classes, 183 enums, 3 interfaces)

## Status (2026-11-28)
- Default PHP input is now phpDocumentor's `structure.xml` (`src/languages/php/phpdoc.rs`). The composer install of phpDocumentor 3.10.0 is blocked by Packagist security advisories on `league/flysystem` 1.x (PKSA-w9tt-7782-78jx covers all 1.x; PKSA-pwh8-d4fr-nywn below 1.1.4), so the XML adapter is written against a shaped fixture, not a real run. No flysystem 1.x release is unaffected, so there is no clean pin.
- The JSON Twig template is in `languages/php/code/extractor/phpdoc-json/` and has not been run. Its JSON adapter is not written.
- The BetterReflection emitter numbers below remain as a comparison only.

## Verdict
- phpDocumentor 3.10.0: no JSON output at all (only HTML templates plus the bundled `xml` template -> structure.xml). Fast (3 s) but lossy: NEEDS XML reader and still misses native types.
- roave/better-reflection 6.75.0 + a small custom emitter: WORKS, real native types, modifiers, attributes, defaults, docblocks. Slow (~4-5 min on 1467 files, 10 MB JSON). Verdict: **needs custom emitter** (source: languages/php/code/extractor/dump-api.php, verified run). No ready-made JSON mode exists in either tool.

## Tooling
- devbox packages: `php@8.5`, `php85Packages.composer@latest` (PHP 8.5.11, Composer 2.10.3). The project needs php ^8.5 and ext-uri; composer was run with `--ignore-platform-req=ext-uri`.
- Emitter deps live outside the project: `composer require roave/better-reflection --ignore-platform-reqs` (6.75.0) in a tool dir; the emitter (copied beside that vendor/) also requires the *target project's* `vendor/autoload.php` so parent classes/interfaces from vendor resolve (without it: IdentifierNotFound on Symfony interfaces).

## Reproduce
```
devbox run -- composer install --no-dev --ignore-platform-req=ext-uri       # in project root (needs vendor/)
# tool dir (once): devbox run -- composer require roave/better-reflection --ignore-platform-reqs ; cp languages/php/code/extractor/dump-api.php there
devbox run -- php -d memory_limit=-1 dump-api.php <project-root> lib <out>/api.json
```
phpDocumentor (alternative): `curl -sL -o phpDocumentor.phar https://github.com/phpDocumentor/phpDocumentor/releases/latest/download/phpDocumentor.phar` then
`devbox run -- php phpDocumentor.phar -d lib -t out --template=xml --no-progress` -> `out/structure.xml` (8.7 MB). The repo's phpdoc.dist.xml only configures HTML.
Input: PHP source dir (+ vendor/ for emitter). Output: single JSON `{tool, classes:[...]}` sorted by FQCN.

## BetterReflection JSON inventory (per class)
name, kind (class/interface/trait/enum), abstract, final, readonly, file, extends, implements (immediate), traits (names), docComment (raw), attributes[{name,args}], deprecated (docblock @deprecated); enum: backingType, cases[{name,value}]; constants[{name,visibility,final,type,value,docComment,deprecated,attributes}]; properties[{name,visibility,static,readonly,promoted,type,hasDefault,default,docComment,deprecated,attributes}]; methods[{name,visibility,static,abstract,final,returnByRef,returnType,parameters[{name,position,type,optional,variadic,byRef,promoted,default{const|value},attributes}],docComment,deprecated,attributes,line,synthetic}].
Types: `{type:"?string"|"A|B"|..., kind: Named/Union/Intersection, nullable}` (native types only).
Only immediate (declared) members are emitted; inheritance is via extends/implements/traits names.

## phpDocumentor XML inventory
class/interface/trait/enum, extends/implements, method (final/abstract/static/visibility/returnByReference), argument (name, default, type), property, constant, docblock with tags (param/return/throws/deprecated/internal with types and generics like `array<string,string>`). Counts seen: 2295 methods, 4941 arguments, 3552 properties, 11 constants.

## Missing / lossy
- phpDocumentor: no JSON; no native return type element (only @return tag), argument type is the docblock type when present; many details (readonly, promoted, attributes, enum backing, first-class union/nullable metadata) not verified present; `@internal` symbols dropped unless `--parseprivate`; XML bloated.
- BetterReflection emitter: docblock types (@param/@return/@throws/generics) are NOT parsed, only the raw docComment string (consumer must parse `@throws`, `@internal`, `@deprecated` text; native `#[Deprecated]` is in attributes). Attribute args reduced to scalars/type names. Non-scalar defaults/const exprs lose structure. Inherited and trait-composed members not expanded (trait names only; trait members not merged into using class). Magic methods (`__call`, @method/@property tags) not modelled. @internal not interpreted (no filter; private/protected included with visibility, consumer filters). Enum interface methods (cases/from/tryFrom) appear as synthetic methods. Namespace/function/global-constant symbols not emitted (classes only). Extra `@throws` is only in raw docs.
- Needs resolvable dependencies (vendor/) and PHP >= project version for stubs; parse of invalid code fails whole run.
## Stability
Both formats are ad hoc: phpDocumentor structure.xml is an internal intermediate (not a documented contract); the emitter schema is ours (stable by construction), BetterReflection API changes across majors (e.g. getImmediateReflectionConstants absent in 6.x, use getImmediateConstants). Pin versions. Output is deterministic (sorted).
## Samples
languages/php/fixtures/samples/better-reflection.sample.json (57 KB subset of 10 MB, entries unmodified), languages/php/fixtures/samples/phpdocumentor-structure.sample.xml (head 150 KB of 8.7 MB, truncated).
