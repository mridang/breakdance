# .NET public API via DocFX raw JSON

Commands: copy languages/dotnet/fixtures/leakdemo, `devbox run -- dotnet build lib/lib.csproj -c Release -o bin`, `devbox run -- dotnet tool install docfx --local` (2.81.0), `devbox run -- dotnet tool run docfx docfx.json`. Metadata src `[{"files":["bin/Demo.Lib.dll"],"src":"."}]`, includePrivateMembers and disableDefaultFilter true; build exportRawModel true, rawModelOutputFolder raw.
Leak check: Client.Peek returns Demo.Lib.Internal.Plumbing, which has no record in the default-filtered run. Client.GetHeaders returns Dep.Headers, which has no record and no href even in the full run, so it is external.

| Field | Where |
|---|---|
| type kind, parent, namespace, uid, fullName | structured |
| base type, interfaces | structured (`inheritance`, `implements`) |
| member kind, param and return type uids (incl. generic `{T}`) | structured (`syntax.parameters`, `syntax.return`) |
| attributes with arguments, type and member | structured (`attributes`, e.g. EditorBrowsable value 1, Obsolete message) |
| typeParameters | ids only, structured |
| visibility, modifiers (static, abstract, const, readonly, virtual) | only in `syntax.content` |
| generic constraints, param and return nullability (`T?`, `string?`) | only in `syntax.content` |
| constant values, param defaults, ref/out/params | only in `syntax.content` |
| `obsolete`, param-level attributes, assembly name of Dep.Headers | absent (`obsolete` is null although ObsoleteAttribute is present) |

Verdict: sufficient with text parsing. Leak detection works from structured data alone; visibility, modifiers, constraints, nullability and constants need a C# signature parser over syntax.content.
Effort: JSON adapter plus signature parser, about 2 to 3 days with tests (estimate, not measured).
Sample: languages/dotnet/fixtures/samples/docfx-rawmodel-sample.json (Client record, bookkeeping keys removed). Correction: research/dotnet.md says attributes are lost; they are structured.
