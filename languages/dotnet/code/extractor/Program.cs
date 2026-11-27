// Emits the public API of a compiled .NET assembly as JSON.
// Usage: ApiDump [--public-only] <assembly.dll> <out.json> [docs.xml] [extra-reference-dir ...]
// By default non-public types and members are emitted with their accurate visibility, so a
// snapshot can show what the public API reaches. --public-only restores the old public-only dump.
using System.Reflection;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Xml.Linq;

var publicOnly = args.Contains("--public-only");
var argv = args.Where(a => a != "--public-only").ToArray();
var asmPath = Path.GetFullPath(argv[0]);
var outPath = argv[1];
var docPath = argv.Length > 2 && argv[2] != "-" ? argv[2] : null;
var refDirs = new List<string> { Path.GetDirectoryName(asmPath)!, Path.GetDirectoryName(typeof(object).Assembly.Location)! };
refDirs.AddRange(argv.Skip(3));
var paths = refDirs.Where(Directory.Exists).SelectMany(d => Directory.GetFiles(d, "*.dll")).GroupBy(Path.GetFileName).Select(g => g.First());
using var mlc = new MetadataLoadContext(new PathAssemblyResolver(paths), typeof(object).Assembly.GetName().Name);
var asm = mlc.LoadFromAssemblyPath(asmPath);

var docs = new Dictionary<string, string>();
if (docPath != null && File.Exists(docPath))
    foreach (var m in XDocument.Load(docPath).Descendants("member"))
        docs[(string?)m.Attribute("name") ?? ""] = string.Concat(m.Elements("summary").Select(e => e.Value)).Trim();

string Doc(string id) => docs.TryGetValue(id, out var d) ? d : null!;
static string Vis(bool pub, bool fam, bool famOrAsm, bool famAndAsm, bool asm) =>
    pub ? "public" : famOrAsm ? "protected internal" : fam ? "protected" : famAndAsm ? "private protected" : asm ? "internal" : "private";

string T(Type t)
{
    if (t.IsGenericParameter) return t.Name;
    if (t.IsByRef) return T(t.GetElementType()!);
    if (t.IsPointer) return T(t.GetElementType()!) + "*";
    if (t.IsArray) return T(t.GetElementType()!) + "[" + new string(',', t.GetArrayRank() - 1) + "]";
    if (t.IsConstructedGenericType)
    {
        var d = t.GetGenericTypeDefinition();
        var a = t.GetGenericArguments();
        if (d.FullName == "System.Nullable`1") return T(a[0]) + "?";
        var n = (d.FullName ?? d.Name); n = n[..n.IndexOf('`')].Replace('+', '.');
        return n + "<" + string.Join(",", a.Select(T)) + ">";
    }
    return (t.FullName ?? t.Name).Replace('+', '.');
}
string Id(Type t) => t.IsGenericParameter ? "`" + t.GenericParameterPosition
    : t.IsByRef ? Id(t.GetElementType()!) + "@"
    : t.IsArray ? Id(t.GetElementType()!) + "[]"
    : t.IsConstructedGenericType ? (t.GetGenericTypeDefinition().FullName!.Split('`')[0].Replace('+', '.')) + "{" + string.Join(",", t.GetGenericArguments().Select(Id)) + "}"
    : (t.FullName ?? t.Name).Replace('+', '.');

IEnumerable<CustomAttributeData> Attrs(IEnumerable<CustomAttributeData> a) => a;
string Val(object? v) => v switch
{
    null => "null",
    Type ty => "typeof(" + T(ty) + ")",
    string s => "\"" + s + "\"",
    System.Collections.IEnumerable e when v is not string => "[" + string.Join(",", e.Cast<object?>().Select(x => x is CustomAttributeTypedArgument c ? Val(c.Value) : Val(x))) + "]",
    _ => Convert.ToString(v, System.Globalization.CultureInfo.InvariantCulture) ?? "null"
};
string[] hidden = { "NullableAttribute", "NullableContextAttribute", "IsReadOnlyAttribute", "CompilerGeneratedAttribute", "NullablePublicOnlyAttribute", "ExtensionAttribute", "IsByRefLikeAttribute", "DefaultMemberAttribute", "AsyncStateMachineAttribute", "DebuggerStepThroughAttribute", "IteratorStateMachineAttribute", "ParamArrayAttribute", "IsUnmanagedAttribute", "RequiredMemberAttribute", "ScopedRefAttribute" };
JsonNode? AttrJson(IList<CustomAttributeData> list, out string? obsolete)
{
    obsolete = null;
    var arr = new JsonArray();
    foreach (var a in list)
    {
        var n = a.AttributeType.Name;
        if (n == "ObsoleteAttribute") obsolete = a.ConstructorArguments.Count > 0 ? (string?)a.ConstructorArguments[0].Value ?? "" : "";
        if (hidden.Contains(n)) continue;
        arr.Add(new JsonObject
        {
            ["type"] = T(a.AttributeType),
            ["args"] = new JsonArray(a.ConstructorArguments.Select(x => (JsonNode?)Val(x.Value)).ToArray()),
            ["named"] = new JsonObject(a.NamedArguments.Select(x => KeyValuePair.Create(x.MemberName, (JsonNode?)Val(x.TypedValue.Value))))
        });
    }
    return arr;
}
// Nullability: first flag of NullableAttribute, else NullableContext of member/type chain. 0 oblivious, 1 not-null, 2 nullable.
byte? Ctx(MemberInfo? m)
{
    for (; m != null; m = m.DeclaringType)
    {
        var c = m.GetCustomAttributesData().FirstOrDefault(x => x.AttributeType.Name == "NullableContextAttribute");
        if (c != null) return (byte)c.ConstructorArguments[0].Value!;
    }
    return null;
}
JsonNode? Nullab(IList<CustomAttributeData> own, Type t, MemberInfo ctxMember)
{
    if (t.IsValueType && !(t.IsConstructedGenericType && t.GetGenericTypeDefinition().FullName == "System.Nullable`1")) return null;
    var a = own.FirstOrDefault(x => x.AttributeType.Name == "NullableAttribute");
    byte? f = null; int[]? raw = null;
    if (a != null)
    {
        var v = a.ConstructorArguments[0];
        if (v.Value is byte b) { f = b; raw = new[] { (int)b }; }
        else if (v.Value is IEnumerable<CustomAttributeTypedArgument> e) { raw = e.Select(x => (int)(byte)x.Value!).ToArray(); f = (byte)raw[0]; }
    }
    f ??= Ctx(ctxMember);
    return f switch { null => "oblivious", 0 => "oblivious", 1 => "notAnnotated", 2 => "annotated", _ => "unknown" };
}
JsonArray Generics(Type[] ga) => new(ga.Select(g => (JsonNode)new JsonObject
{
    ["name"] = g.Name,
    ["variance"] = (g.GenericParameterAttributes & GenericParameterAttributes.VarianceMask) switch { GenericParameterAttributes.Covariant => "out", GenericParameterAttributes.Contravariant => "in", _ => "" },
    ["constraints"] = new JsonArray(new[]
    {
        (g.GenericParameterAttributes & GenericParameterAttributes.ReferenceTypeConstraint) != 0 ? "class" : null,
        (g.GenericParameterAttributes & GenericParameterAttributes.NotNullableValueTypeConstraint) != 0 ? "struct" : null,
        (g.GenericParameterAttributes & GenericParameterAttributes.DefaultConstructorConstraint) != 0 && (g.GenericParameterAttributes & GenericParameterAttributes.NotNullableValueTypeConstraint) == 0 ? "new()" : null,
    }.Concat(g.GetGenericParameterConstraints().Select(c => c.FullName == "System.ValueType" ? null : T(c))).Where(x => x != null).Select(x => (JsonNode?)x).ToArray())
}).ToArray());

JsonArray Params(MethodBase m) => new(m.GetParameters().Select(p =>
{
    var pt = p.ParameterType;
    var o = new JsonObject
    {
        ["name"] = p.Name, ["position"] = p.Position, ["type"] = T(pt),
        ["modifier"] = p.IsOut ? "out" : pt.IsByRef ? (p.IsIn ? "in" : "ref") : p.GetCustomAttributesData().Any(a => a.AttributeType.Name == "ParamArrayAttribute") ? "params" : "",
        ["nullable"] = Nullab(p.GetCustomAttributesData(), pt.IsByRef ? pt.GetElementType()! : pt, m),
        ["hasDefault"] = p.HasDefaultValue,
    };
    if (p.HasDefaultValue) o["default"] = Val(p.RawDefaultValue);
    return (JsonNode)o;
}).ToArray());

string MethodId(MethodBase m)
{
    var name = m.IsConstructor ? "#ctor" : m.Name.Replace('.', '#');
    var g = m.IsGenericMethod ? "``" + m.GetGenericArguments().Length : "";
    var ps = m.GetParameters();
    var s = (m.IsConstructor ? "M:" : "M:") + Id(m.DeclaringType!) + "." + name + g + (ps.Length > 0 ? "(" + string.Join(",", ps.Select(p => Id(p.ParameterType))) + ")" : "");
    return s;
}
bool Exposed(MethodBase m) => m.IsPublic || m.IsFamily || m.IsFamilyOrAssembly;
bool Keep(MethodBase m) => !publicOnly || Exposed(m);
int AccRank(MethodBase m) => m.IsPublic ? 0 : m.IsFamilyOrAssembly ? 1 : m.IsFamily ? 2 : m.IsAssembly ? 3 : m.IsFamilyAndAssembly ? 4 : 5;
string MVis(MethodBase m) => Vis(m.IsPublic, m.IsFamily, m.IsFamilyOrAssembly, m.IsFamilyAndAssembly, m.IsAssembly);
JsonArray Mods(MethodBase m)
{
    var l = new List<string>();
    if (m.IsStatic) l.Add("static");
    if (m.IsAbstract) l.Add("abstract");
    else if (m.IsVirtual && !m.IsFinal) l.Add(m.Attributes.HasFlag(MethodAttributes.NewSlot) ? "virtual" : "override");
    if (m.IsVirtual && m.IsFinal && !m.DeclaringType!.IsInterface && !m.Attributes.HasFlag(MethodAttributes.NewSlot)) l.Add("sealed override");
    return new JsonArray(l.Select(x => (JsonNode)x).ToArray());
}

JsonObject Method(MethodInfo m)
{
    var attrs = m.GetCustomAttributesData();
    var o = new JsonObject
    {
        ["kind"] = m.IsSpecialName && m.Name.StartsWith("op_") ? "operator" : "method",
        ["name"] = m.Name, ["id"] = MethodId(m), ["visibility"] = MVis(m), ["modifiers"] = Mods(m),
        ["isExtension"] = attrs.Any(a => a.AttributeType.Name == "ExtensionAttribute"),
        ["isAsync"] = attrs.Any(a => a.AttributeType.Name == "AsyncStateMachineAttribute"),
        ["generics"] = Generics(m.IsGenericMethod ? m.GetGenericArguments() : Type.EmptyTypes),
        ["parameters"] = Params(m), ["returnType"] = T(m.ReturnType),
        ["returnNullable"] = Nullab(m.ReturnParameter.GetCustomAttributesData(), m.ReturnType, m),
    };
    o["attributes"] = AttrJson(attrs, out var ob); o["obsolete"] = ob; o["doc"] = Doc(MethodId(m));
    return o;
}

JsonObject Type_(Type t)
{
    var kind = t.IsEnum ? "enum" : t.IsInterface ? "interface" : t.IsValueType ? "struct" : t.BaseType?.FullName == "System.MulticastDelegate" ? "delegate" : "class";
    var mods = new List<string>();
    if (t.IsAbstract && t.IsSealed) mods.Add("static"); else { if (t.IsAbstract && !t.IsInterface) mods.Add("abstract"); if (t.IsSealed && kind == "class") mods.Add("sealed"); }
    var attrs = t.GetCustomAttributesData();
    var cid = "T:" + Id(t);
    var o = new JsonObject
    {
        ["kind"] = kind, ["name"] = t.Name, ["fullName"] = T(t), ["namespace"] = t.Namespace,
        ["declaringType"] = t.DeclaringType == null ? null : T(t.DeclaringType),
        ["visibility"] = Vis(t.IsPublic || t.IsNestedPublic, t.IsNestedFamily, t.IsNestedFamORAssem, t.IsNestedFamANDAssem, t.IsNotPublic || t.IsNestedAssembly),
        ["modifiers"] = new JsonArray(mods.Select(x => (JsonNode)x).ToArray()),
        ["isReadonlyStruct"] = kind == "struct" && t.GetCustomAttributesData().Any(a => a.AttributeType.Name == "IsReadOnlyAttribute"),
        ["generics"] = Generics(t.IsGenericTypeDefinition ? t.GetGenericArguments() : Type.EmptyTypes),
        ["baseType"] = t.BaseType == null || kind is "enum" or "struct" ? null : T(t.BaseType),
        ["interfaces"] = new JsonArray(t.GetInterfaces().Select(i => (JsonNode)T(i)).ToArray()),
    };
    o["attributes"] = AttrJson(attrs, out var ob); o["obsolete"] = ob; o["doc"] = Doc(cid);
    if (t.IsEnum)
    {
        o["underlyingType"] = T(t.GetEnumUnderlyingType());
        o["isFlags"] = attrs.Any(a => a.AttributeType.Name == "FlagsAttribute");
    }
    var members = new JsonArray();
    var bf = BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance | BindingFlags.Static | BindingFlags.DeclaredOnly;
    foreach (var c in t.GetConstructors(bf).Where(Keep))
    {
        var a = c.GetCustomAttributesData();
        var m = new JsonObject { ["kind"] = "constructor", ["name"] = t.Name, ["id"] = MethodId(c), ["visibility"] = MVis(c), ["modifiers"] = Mods(c), ["parameters"] = Params(c) };
        m["attributes"] = AttrJson(a, out var ob2); m["obsolete"] = ob2; m["doc"] = Doc(MethodId(c)); members.Add(m);
    }
    foreach (var m in t.GetMethods(bf).Where(m => Keep(m) && !(m.IsSpecialName && (m.Name.StartsWith("get_") || m.Name.StartsWith("set_") || m.Name.StartsWith("add_") || m.Name.StartsWith("remove_")))))
        if (!(t.IsEnum)) members.Add(Method(m));
    foreach (var p in t.GetProperties(bf))
    {
        var g = p.GetMethod; var s = p.SetMethod;
        var acc = new[] { g, s }.Where(x => x != null && Keep(x!)).Select(x => x!).ToArray();
        if (acc.Length == 0) continue;
        var top = acc.OrderBy(AccRank).First();
        var attrs2 = p.GetCustomAttributesData();
        var idx = p.GetIndexParameters();
        var pid = "P:" + Id(t) + "." + p.Name + (idx.Length > 0 ? "(" + string.Join(",", idx.Select(i => Id(i.ParameterType))) + ")" : "");
        var o2 = new JsonObject
        {
            ["kind"] = idx.Length > 0 ? "indexer" : "property", ["name"] = p.Name, ["id"] = pid, ["visibility"] = MVis(top), ["modifiers"] = Mods(top),
            ["type"] = T(p.PropertyType), ["nullable"] = Nullab(attrs2, p.PropertyType, p),
            ["parameters"] = idx.Length > 0 ? Params(g ?? s!) : new JsonArray(),
            ["getter"] = g != null && Keep(g) ? MVis(g) : null,
            ["setter"] = s != null && Keep(s) ? MVis(s) : null,
            ["setterIsInit"] = s != null && s.ReturnParameter.GetRequiredCustomModifiers().Any(x => x.FullName == "System.Runtime.CompilerServices.IsExternalInit"),
        };
        o2["attributes"] = AttrJson(attrs2, out var ob3); o2["obsolete"] = ob3; o2["doc"] = Doc(pid); members.Add(o2);
    }
    foreach (var f in t.GetFields(bf).Where(f => !publicOnly || f.IsPublic || f.IsFamily || f.IsFamilyOrAssembly))
    {
        if (t.IsEnum && f.IsSpecialName) continue;
        var attrs3 = f.GetCustomAttributesData();
        var fm = new List<string>();
        if (f.IsLiteral) fm.Add("const"); else { if (f.IsStatic) fm.Add("static"); if (f.IsInitOnly) fm.Add("readonly"); }
        var o3 = new JsonObject
        {
            ["kind"] = t.IsEnum ? "enumMember" : "field", ["name"] = f.Name, ["id"] = "F:" + Id(t) + "." + f.Name,
            ["visibility"] = Vis(f.IsPublic, f.IsFamily, f.IsFamilyOrAssembly, f.IsFamilyAndAssembly, f.IsAssembly),
            ["modifiers"] = new JsonArray(fm.Select(x => (JsonNode)x).ToArray()), ["type"] = T(f.FieldType), ["nullable"] = Nullab(attrs3, f.FieldType, f),
        };
        if (f.IsLiteral) o3["constantValue"] = Val(f.GetRawConstantValue());
        o3["attributes"] = AttrJson(attrs3, out var ob4); o3["obsolete"] = ob4; o3["doc"] = Doc("F:" + Id(t) + "." + f.Name); members.Add(o3);
    }
    foreach (var e in t.GetEvents(bf))
    {
        var ad = e.AddMethod; if (ad == null || !Keep(ad)) continue;
        var o4 = new JsonObject { ["kind"] = "event", ["name"] = e.Name, ["id"] = "E:" + Id(t) + "." + e.Name, ["visibility"] = MVis(ad), ["modifiers"] = Mods(ad), ["type"] = T(e.EventHandlerType!) };
        o4["attributes"] = AttrJson(e.GetCustomAttributesData(), out var ob5); o4["obsolete"] = ob5; members.Add(o4);
    }
    o["members"] = members;
    return o;
}

var types = new JsonArray();
void Walk(Type t)
{
    if (t.Name.StartsWith("<") || t.GetCustomAttributesData().Any(a => a.AttributeType.Name == "CompilerGeneratedAttribute")) return;
    var vis = t.IsPublic || t.IsNestedPublic || t.IsNestedFamily || t.IsNestedFamORAssem;
    if (publicOnly && !vis) return;
    types.Add(Type_(t));
    foreach (var n in t.GetNestedTypes(BindingFlags.Public | BindingFlags.NonPublic)) Walk(n);
}
foreach (var t in asm.GetTypes().Where(t => t.DeclaringType == null).OrderBy(t => t.FullName, StringComparer.Ordinal)) Walk(t);

var root = new JsonObject
{
    ["schema"] = "dotnet-api-dump/1",
    ["assembly"] = asm.GetName().Name, ["version"] = asm.GetName().Version?.ToString(),
    ["targetFramework"] = asm.GetCustomAttributesData().FirstOrDefault(a => a.AttributeType.Name == "TargetFrameworkAttribute")?.ConstructorArguments[0].Value as string,
    ["references"] = new JsonArray(asm.GetReferencedAssemblies().Select(r => (JsonNode)$"{r.Name} {r.Version}").ToArray()),
    ["types"] = types
};
File.WriteAllText(outPath, root.ToJsonString(new JsonSerializerOptions { WriteIndented = true }), new UTF8Encoding(false));
Console.WriteLine($"{types.Count} types -> {outPath}");
