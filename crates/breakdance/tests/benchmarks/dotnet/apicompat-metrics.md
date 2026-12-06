# .NET breakage: Microsoft.DotNet.ApiCompat against the 19 hand-written cases

This scores Microsoft.DotNet.ApiCompat.Tool 8.0.428 on the 19 hand-written pairs in `cases/`. The per-case verdicts and full tool output are in `apicompat-results.tsv` next to this file.

The tool is the maintained command-line form of ApiCompat. It compares compiled assemblies, not source, so each `old/Lib.cs` and `new/Lib.cs` was built to a DLL first with the .NET 8.0.425 SDK (`net8.0`, Release, no package references). It was run from the 8.0.428 tool package because that matches the SDK major version. The 9.0 and 11.0 tool packages were not used.

Command used, per case:

```
dotnet build <case>/<side>/Lib.csproj -c Release -o out/<case>/<side>
dotnet Microsoft.DotNet.ApiCompat.Tool.dll --left-assembly out/<case>/old/Lib.dll --right-assembly out/<case>/new/Lib.dll --left-assembly-references <ref dir> --right-assembly-references <ref dir>
```

Here `<ref dir>` is the `Microsoft.NETCore.App.Ref/8.0.31/ref/net8.0` folder of the SDK. The tool exits 0 even when it reports breaking changes, so the verdict is read from the output: a line starting `CP0` means BREAKING, and the message "ran successfully without finding any breaking changes" means NOT_BREAKING. A build failure or unreadable output would be ERR. No case produced ERR.

Counts use BREAKING as the positive label and the 14 cases labelled `breaking` as positives.

| Tool | TP | FN | FP | TN | ERR | Excluded |
| --- | --- | --- | --- | --- | --- | --- |
| ApiCompat 8.0.428 | 12 | 2 | 1 | 3 | 0 | 1 (`review`) |

The `review` label (case 18, return type changed) is not a binary label, so it is left out of the four counts. The tool reports it as BREAKING, and the match column says `n/a` for it. If it were counted as a positive the result would be TP 13, FN 2, FP 1, TN 3.

The two misses are case 09 (an instance method made static, which the tool does not report) and case 19 (a generic constraint added, which the tool does not report). The one false positive is case 06, where an optional parameter is added. The tool reports the old `Run(int)` overload as removed, which is a real binary change in .NET even though the source-level label says none. That disagreement is probably in the label, not the tool, but the labels were not checked against a second source.

The labels are hand-written and not independent. They were written before any run, but they were written by the same author who chose the cases and the rules, so the counts measure agreement with those labels and not accuracy on an independent corpus.
