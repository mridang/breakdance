# dart_apitool baseline on the Dart benchmark cases

This file records the original Dart tool, dart_apitool, run over the 27 cases in the bench-dart set. The per-case verdicts and full output are in apitool-results.tsv beside this file.

## Tool and toolchain

- Tool: dart_apitool 0.23.2 (BMW Tech), installed from pub.dev with `dart pub global activate dart_apitool 0.23.2`.
- SDK: Dart 3.13.0, pinned through devbox (`dart@3.13.0`) in a scratch environment outside the repository.
- Command for each case: `dart pub global run dart_apitool:main diff --old <old-ref> --new <new-ref> --report-format json --report-file-path <file>`, run with PUB_CACHE set to the scratch cache.
- Verdict rule: a case is "breaking" when the JSON report's `report.breakingChanges` tree contains any change with `isBreaking` true. Otherwise it is "not breaking". The version-check exit code is not used.
- Local cases use the test packages shipped in the dart_apitool 0.23.2 source tree (`test/test_packages`).
- Pub cases use `pub://name/version` references.
- Git cases with no subdirectory use `git://https://URL:ref`. The native_data_assets case lives in a subdirectory, which the tool cannot address, so it was cloned, checked out at the pinned commit, and passed as a directory path.

## Counts (27 cases, expected breaking: 13)

- TP 10
- FN 0
- FP 6
- TN 7
- ERR 4
- Matches: 17 of 23 runnable cases (TP + TN); 6 disagreements (FP).

## ERR cases

- xterm_2_5pre_to_2_6 and device_info_plus_platform_interface_2_2_to_2_4: the packages require the Flutter SDK, which is not installed in the scratch environment.
- cloud_firestore_4_3_1_to_4_3_2: the package requires the Flutter SDK (`flutter: command not found`).
- xterm_1_3_to_2_0: the package is pre-null-safety (SDK lower bound 2.7), which Dart 3.13 cannot resolve.

## Disagreements (FP)

- dynamic_to_object, widening_params: the only breaking change is "Entry point removed". The fixtures use different entry file names on each side, so this comes from the fixture layout and not from the API.
- return_narrowing: reported as breaking through field type changes (String? to String, num to int), not return types.
- enum_add_ctor_tostring: reported as breaking because a field `val` is removed.
- experimental_removed: reported as breaking because a method `newMethod` is removed.
- sqflite_common_2_3_to_2_4_ignore_required: the label comes from an oracle run with the ignore-required option. Run with `--ignore-requiredness` as a supplementary check (not counted), the tool reports not breaking, which matches the label.

## Label discrepancy

The task brief said 10 breaking cases. The cases.tsv set has 13 cases with expected true, which is what these counts use.
