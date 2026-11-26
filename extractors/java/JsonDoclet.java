import com.sun.source.doctree.DocCommentTree;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import javax.lang.model.SourceVersion;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.ElementFilter;
import jdk.javadoc.doclet.*;

/**
 * Emits the API of the documented packages as one JSON file. Option: -o FILE. Which members are
 * included follows javadoc's -public/-protected/-package/-private; package-private ones carry no
 * visibility modifier.
 */
public class JsonDoclet implements Doclet {
  private Path out = Path.of("api.json");
  private DocletEnvironment env;

  public void init(Locale l, Reporter r) {}
  public String getName() { return "JsonDoclet"; }
  public Set<? extends Option> getSupportedOptions() {
    return Set.of(new Option() {
      public int getArgumentCount() { return 1; }
      public String getDescription() { return "output file"; }
      public Kind getKind() { return Kind.STANDARD; }
      public List<String> getNames() { return List.of("-o"); }
      public String getParameters() { return "file"; }
      public boolean process(String o, List<String> a) { out = Path.of(a.get(0)); return true; }
    });
  }
  public SourceVersion getSupportedSourceVersion() { return SourceVersion.latest(); }

  public boolean run(DocletEnvironment e) {
    env = e;
    StringBuilder sb = new StringBuilder("{\"format\":\"java-api/1\",\"types\":[");
    boolean first = true;
    for (TypeElement t : ElementFilter.typesIn(e.getIncludedElements())) {
      if (!first) sb.append(',');
      first = false;
      type(sb, t);
    }
    sb.append("]}");
    try { Files.writeString(out, sb.toString(), StandardCharsets.UTF_8); }
    catch (IOException ex) { throw new UncheckedIOException(ex); }
    return true;
  }

  private void type(StringBuilder sb, TypeElement t) {
    sb.append('{');
    kv(sb, "kind", t.getKind().name()); sb.append(',');
    kv(sb, "qualifiedName", t.getQualifiedName().toString()); sb.append(',');
    kv(sb, "nesting", t.getNestingKind().name()); sb.append(',');
    common(sb, t); sb.append(',');
    sb.append("\"typeParameters\":"); tparams(sb, t.getTypeParameters()); sb.append(',');
    sb.append("\"superclass\":"); sb.append(t.getSuperclass().getKind() == TypeKind.NONE ? "null" : str(t.getSuperclass().toString())); sb.append(',');
    sb.append("\"interfaces\":["); join(sb, t.getInterfaces().stream().map(x -> str(x.toString())).toList()); sb.append("],");
    sb.append("\"permits\":["); join(sb, t.getPermittedSubclasses().stream().map(x -> str(x.toString())).toList()); sb.append("],");
    sb.append("\"members\":[");
    boolean first = true;
    for (Element m : t.getEnclosedElements()) {
      if (!env.isIncluded(m) && !(m.getKind() == ElementKind.ENUM_CONSTANT)) continue;
      if (m instanceof TypeElement) continue; // nested types are listed at top level
      String s = member(m);
      if (s == null) continue;
      if (!first) sb.append(',');
      first = false;
      sb.append(s);
    }
    sb.append("]}");
  }

  private String member(Element m) {
    StringBuilder sb = new StringBuilder("{");
    kv(sb, "kind", m.getKind().name()); sb.append(',');
    kv(sb, "name", m.getSimpleName().toString()); sb.append(',');
    common(sb, m);
    if (m instanceof ExecutableElement x) {
      sb.append(",\"typeParameters\":"); tparams(sb, x.getTypeParameters());
      sb.append(",\"returnType\":").append(str(x.getReturnType().toString()));
      sb.append(",\"varArgs\":").append(x.isVarArgs());
      sb.append(",\"default\":").append(x.isDefault());
      sb.append(",\"defaultValue\":").append(x.getDefaultValue() == null ? "null" : str(x.getDefaultValue().toString()));
      sb.append(",\"parameters\":[");
      join(sb, x.getParameters().stream().map(p -> "{\"name\":" + str(p.getSimpleName().toString())
          + ",\"type\":" + str(p.asType().toString()) + ",\"annotations\":" + annos(p) + "}").toList());
      sb.append("],\"throws\":[");
      join(sb, x.getThrownTypes().stream().map(y -> str(y.toString())).toList());
      sb.append(']');
    } else if (m instanceof VariableElement v) {
      sb.append(",\"type\":").append(str(v.asType().toString()));
      Object c = v.getConstantValue();
      sb.append(",\"constantValue\":").append(c == null ? "null" : str(c.toString()));
    } else return null;
    return sb.append('}').toString();
  }

  private void common(StringBuilder sb, Element e) {
    sb.append("\"modifiers\":[");
    join(sb, e.getModifiers().stream().map(x -> str(x.toString())).toList());
    sb.append("],\"annotations\":").append(annos(e));
    sb.append(",\"deprecated\":").append(env.getElementUtils().isDeprecated(e));
    DocCommentTree d = env.getDocTrees().getDocCommentTree(e);
    sb.append(",\"doc\":").append(d == null ? "null" : str(env.getElementUtils().getDocComment(e)));
  }

  private String annos(Element e) {
    List<String> l = new ArrayList<>();
    for (AnnotationMirror a : e.getAnnotationMirrors()) l.add(str(a.toString()));
    return "[" + String.join(",", l) + "]";
  }

  private void tparams(StringBuilder sb, List<? extends TypeParameterElement> ps) {
    sb.append('[');
    join(sb, ps.stream().map(p -> "{\"name\":" + str(p.getSimpleName().toString()) + ",\"bounds\":["
        + String.join(",", p.getBounds().stream().map(b -> str(b.toString())).toList()) + "]}").toList());
    sb.append(']');
  }

  private static void kv(StringBuilder sb, String k, String v) { sb.append('"').append(k).append("\":").append(str(v)); }
  private static void join(StringBuilder sb, List<String> l) { sb.append(String.join(",", l)); }
  private static String str(String s) {
    StringBuilder b = new StringBuilder("\"");
    for (char c : s.toCharArray()) {
      switch (c) {
        case '"' -> b.append("\\\""); case '\\' -> b.append("\\\\");
        case '\n' -> b.append("\\n"); case '\r' -> b.append("\\r"); case '\t' -> b.append("\\t");
        default -> { if (c < 0x20) b.append(String.format("\\u%04x", (int) c)); else b.append(c); }
      }
    }
    return b.append('"').toString();
  }
}
