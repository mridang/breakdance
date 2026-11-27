package dep;

/** A dependency type that must not leak through the library API. */
public class Headers {
  public String get(String name) { return null; }
}
