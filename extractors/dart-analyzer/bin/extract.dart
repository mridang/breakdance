// Dumps the exported public API of a Dart package as JSON using analyzer's resolved element model.
// Usage: dart run bin/extract.dart <package_dir> [entry_lib_relative_to_pkg, default lib/<name>.dart]
import 'dart:convert';
import 'dart:io';
import 'package:analyzer/dart/analysis/analysis_context_collection.dart';
import 'package:analyzer/dart/analysis/results.dart';
import 'package:analyzer/dart/element/element.dart';
import 'package:analyzer/dart/element/nullability_suffix.dart';
import 'package:analyzer/dart/element/type.dart';

// Every interface element named by a public signature, recorded by `ty` as the dump is built.
final Set<InterfaceElement> referenced = {};

void noteType(DartType t) {
  if (t is InterfaceType) {
    referenced.add(t.element);
    for (final a in t.typeArguments) {
      noteType(a);
    }
  } else if (t is FunctionType) {
    noteType(t.returnType);
    for (final p in t.formalParameters) {
      noteType(p.type);
    }
  } else if (t is RecordType) {
    for (final f in t.positionalFields) {
      noteType(f.type);
    }
    for (final f in t.namedFields) {
      noteType(f.type);
    }
  }
}

String ty(DartType t) {
  noteType(t);
  return t.getDisplayString();
}

List<String> annos(Element e) => [
      for (final a in e.metadata.annotations) a.toSource().replaceFirst('@', '')
    ];

Map<String, dynamic> typeParams(List<TypeParameterElement> ps) => {
      if (ps.isNotEmpty)
        'typeParameters': [
          for (final p in ps)
            {'name': p.name ?? '', if (p.bound != null) 'bound': ty(p.bound!)}
        ]
    };

Map<String, dynamic> common(Element e) => {
      'name': e.name ?? '',
      if (e.documentationComment != null) 'doc': e.documentationComment,
      if (annos(e).isNotEmpty) 'annotations': annos(e),
      if (e.metadata.hasDeprecated)
        'deprecated': true,
    };

Map<String, dynamic> param(FormalParameterElement p) => {
      'name': p.name ?? '',
      'type': ty(p.type),
      'kind': p.isRequiredNamed
          ? 'requiredNamed'
          : p.isNamed
              ? 'optionalNamed'
              : p.isOptionalPositional
                  ? 'optionalPositional'
                  : 'requiredPositional',
      'nullable': p.type.nullabilitySuffix == NullabilitySuffix.question,
      if (p.defaultValueCode != null) 'default': p.defaultValueCode,
      if (p is FieldFormalParameterElement) 'initializingFormal': true,
      if (p is SuperFormalParameterElement) 'superFormal': true,
      if (p.isCovariant) 'covariant': true,
    };

Map<String, dynamic> executable(ExecutableElement e) => {
      ...common(e),
      'returnType': ty(e.returnType),
      ...typeParams(e.typeParameters),
      'parameters': [for (final p in e.formalParameters) param(p)],
      if (e.isStatic) 'static': true,
      if (e.isAbstract) 'abstract': true,
      if (e.isExternal) 'external': true,
      if (e.firstFragment.isAsynchronous) 'async': true,
      if (e.firstFragment.isGenerator) 'generator': true,
    };

bool pub(Element e) => e.isPublic;

Map<String, dynamic> members(InterfaceElement c) => {
      if (c.supertype != null && !c.supertype!.isDartCoreObject)
        'extends': ty(c.supertype!),
      if (c.interfaces.isNotEmpty) 'implements': [for (final i in c.interfaces) ty(i)],
      if (c.mixins.isNotEmpty) 'mixins': [for (final i in c.mixins) ty(i)],
      if (c is MixinElement)
        'on': [for (final i in c.superclassConstraints) ty(i)],
      'constructors': [
        for (final k in c.constructors.where(pub))
          {
            ...executable(k),
            'ctorKind': k.isFactory
                ? 'factory'
                : k.isGenerative
                    ? 'generative'
                    : 'other',
            if (k.isConst) 'const': true,
            if (k.isDefaultConstructor) 'default': true,
            if (k.redirectedConstructor != null)
              'redirectsTo': k.redirectedConstructor!.displayName,
          }
      ],
      'methods': [for (final m in c.methods.where(pub)) executable(m)],
      'getters': [for (final g in c.getters.where(pub)) executable(g)],
      'setters': [for (final s in c.setters.where(pub)) executable(s)],
      'fields': [
        for (final f in c.fields.where(pub))
          {
            ...common(f),
            'type': ty(f.type),
            'nullable': f.type.nullabilitySuffix == NullabilitySuffix.question,
            if (f.isStatic) 'static': true,
            if (f.isFinal) 'final': true,
            if (f.isConst) 'const': true,
            if (f.isLate) 'late': true,
            if (f.isOriginDeclaration == false) 'synthetic': true,
            if (f.constantInitializer != null)
              'initializer': f.constantInitializer!.toSource(),
          }
      ],
    };

Map<String, dynamic> cls(InterfaceElement c) {
  final kind = c is ClassElement
      ? 'class'
      : c is MixinElement
          ? 'mixin'
          : c is EnumElement
              ? 'enum'
              : 'other';
  return {
    'kind': kind,
    ...common(c),
    ...typeParams(c.typeParameters),
    if (c is ClassElement) ...{
      if (c.isAbstract) 'abstract': true,
      if (c.isSealed) 'sealed': true,
      if (c.isBase) 'base': true,
      if (c.isFinal) 'final': true,
      if (c.isInterface) 'interface': true,
      if (c.isMixinClass) 'mixinClass': true,
    },
    if (c is MixinElement && c.isBase) 'base': true,
    if (c is EnumElement)
      'constants': [for (final f in c.fields.where((f) => f.isEnumConstant)) f.name],
    ...members(c),
  };
}

Future<void> main(List<String> args) async {
  final pkg = Directory(args[0]).resolveSymbolicLinksSync();
  final name = RegExp(r'^name:\s*(\S+)', multiLine: true)
      .firstMatch(File('$pkg/pubspec.yaml').readAsStringSync())!
      .group(1)!;
  final entry = args.length > 1 ? args[1] : 'lib/$name.dart';
  final ctx = AnalysisContextCollection(includedPaths: [pkg]).contextFor('$pkg/$entry');
  final res = await ctx.currentSession.getLibraryByUri('package:$name/${entry.substring(4)}');
  if (res is! LibraryElementResult) throw 'cannot resolve $entry: $res';
  final lib = res.element;
  final ex = lib.exportNamespace.definedNames2;
  final names = ex.keys.where((n) => !n.startsWith('_')).toList()..sort();
  final out = <String, List<Map<String, dynamic>>>{
    'classes': [], 'mixins': [], 'enums': [], 'extensions': [],
    'extensionTypes': [], 'typedefs': [], 'functions': [], 'variables': [],
    'getters': [], 'setters': [],
  };
  for (final n in names) {
    final e = ex[n]!;
    final decl = e.library?.uri.toString();
    final base = {'declaredIn': decl, 'exportedAs': n};
    if (e is ClassElement) {
      out['classes']!.add({...base, ...cls(e)});
    } else if (e is MixinElement) {
      out['mixins']!.add({...base, ...cls(e)});
    } else if (e is EnumElement) {
      out['enums']!.add({...base, ...cls(e)});
    } else if (e is ExtensionElement) {
      out['extensions']!.add({...base, ...common(e), ...typeParams(e.typeParameters),
        'extendedType': ty(e.extendedType),
        'methods': [for (final m in e.methods.where(pub)) executable(m)],
        'getters': [for (final m in e.getters.where(pub)) executable(m)],
        'setters': [for (final m in e.setters.where(pub)) executable(m)]});
    } else if (e is ExtensionTypeElement) {
      out['extensionTypes']!.add({...base, ...cls(e), 'representation': ty(e.representation.type)});
    } else if (e is TypeAliasElement) {
      out['typedefs']!.add({...base, ...common(e), ...typeParams(e.typeParameters),
        'aliasedType': ty(e.aliasedType)});
    } else if (e is TopLevelFunctionElement) {
      out['functions']!.add({...base, ...executable(e)});
    } else if (e is GetterElement) {
      out['getters']!.add({...base, ...executable(e)});
    } else if (e is SetterElement) {
      out['setters']!.add({...base, ...executable(e)});
    } else if (e is TopLevelVariableElement) {
      out['variables']!.add({...base, ...common(e), 'type': ty(e.type),
        if (e.isConst) 'const': true, if (e.isFinal) 'final': true});
    }
  }
  // Declarations are keyed by declaring library and name, because the analyzer may hand back
  // different element objects for the same declaration.
  String key(Element e) => '${e.library?.uri}#${e.name}';
  bool own(Element e) => (e.library?.uri.toString() ?? '').startsWith('package:$name/');
  final emitted = {for (final e in ex.values) key(e)};
  // Package-owned types that the public API names but the entry does not export (private or
  // hidden by a show/hide or a missing export), with their members, followed transitively.
  final hidden = <Map<String, dynamic>>[];
  while (true) {
    final next = [
      for (final e in referenced)
        if (own(e) && !emitted.contains(key(e))) e
    ];
    if (next.isEmpty) break;
    for (final e in next) {
      emitted.add(key(e));
      hidden.add({
        'exported': false,
        'declaredIn': e.library?.uri.toString(),
        ...cls(e),
      });
    }
  }
  // Every type named by the public API, with the library that declares it, so a consumer can
  // tell this package's types, dependencies and dart: builtins apart. A name shared by several
  // libraries lists them all.
  final refTypes = <String, Set<String>>{};
  for (final e in referenced) {
    refTypes.putIfAbsent(e.name ?? '', () => {}).add(e.library?.uri.toString() ?? '');
  }
  final exports = [
    for (final f in lib.fragments)
      for (final x in f.libraryExports)
        {
          'uri': (x.uri is DirectiveUriWithRelativeUriString) ? (x.uri as DirectiveUriWithRelativeUriString).relativeUriString : x.uri.toString(),
          'show': [for (final c in x.combinators.whereType<ShowElementCombinator>()) ...c.shownNames],
          'hide': [for (final c in x.combinators.whereType<HideElementCombinator>()) ...c.hiddenNames],
        }
  ];
  stdout.writeln(const JsonEncoder.withIndent('  ').convert({
    'package': name,
    'entry': entry,
    'exports': exports,
    ...out,
    'hidden': hidden,
    'referencedTypes': {
      for (final k in refTypes.keys.toList()..sort())
        k: refTypes[k]!.toList()..sort(),
    },
  }));
}
