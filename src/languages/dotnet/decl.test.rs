//! Unit tests for `decl`, kept beside the code they check.

use super::*;

#[test]
/// The access keyword may be two words, and the modifiers come after it in order.
fn keywords_read_two_word_access_and_modifiers() {
    let decl = Decl::new("[Obsolete]\nprotected internal static async Task Run()");
    assert_eq!(decl.access.as_deref(), Some("protected internal"));
    assert_eq!(decl.modifiers, vec!["static", "async"]);
    assert_eq!(decl.rest, "Task Run()");
    assert!(decl.has("async"));
}

#[test]
/// A declaration with no access keyword has none.
fn missing_access_is_none() {
    let decl = Decl::new("void Secret()");
    assert_eq!(decl.access, None);
    assert_eq!(decl.rest, "void Secret()");
}

#[test]
/// A split keeps empty parts in the middle and drops an empty last one.
fn split_keeps_inner_empty_parts() {
    assert_eq!(Decl::split("a, Map<K, V>, b"), vec!["a", "Map<K, V>", "b"]);
    assert_eq!(Decl::split(",x,"), vec!["", "x"]);
}

#[test]
/// Each parameter gives its keyword, receiver flag, default, shown type and name.
fn params_read_keywords_defaults_and_names() {
    let decl = Decl::new("public static void F(this ref int a, [NotNull] string s = \", \")");
    let params = decl.params();
    assert_eq!(params.len(), 2);
    assert_eq!(params[0].modifier().as_deref(), Some("ref"));
    assert!(params[0].this());
    assert_eq!(
        params[0].parts(),
        (Some("this".into()), "int".into(), "a".into())
    );
    assert_eq!(params[1].default().as_deref(), Some("\", \""));
    assert_eq!(params[1].parts().1, "string");
}

#[test]
/// The parameter list of an indexer is its bracketed list, and a generic list is passed over.
fn params_of_an_indexer_and_a_generic_method() {
    let indexer = Decl::new("public T this[int i, string k] { get; }");
    assert_eq!(indexer.params().len(), 2);
    let generic = Decl::new("public U Map<U>(Func<T, U> f)");
    assert_eq!(generic.params()[0].parts().1, "Func<T, U>");
}

#[test]
/// Return types come from before the name, after `operator` for a conversion, and before
/// `this` for an indexer; a constructor has none.
fn returns_by_kind() {
    let returns = |text: &str, kind: &str| Decl::new(text).returns(kind);
    assert_eq!(
        returns("public int Count { get; }", "property").as_deref(),
        Some("int")
    );
    let conversion = "public static implicit operator T(Box<T> b)";
    assert_eq!(returns(conversion, "operator").as_deref(), Some("T"));
    let plus = "public static Box operator +(Box a, Box b)";
    assert_eq!(returns(plus, "operator").as_deref(), Some("Box"));
    let indexer = "public T this[int i] { get; }";
    assert_eq!(returns(indexer, "property").as_deref(), Some("T"));
    assert_eq!(
        returns("public event Action E", "event").as_deref(),
        Some("Action")
    );
    assert_eq!(returns("public Box()", "constructor"), None);
}

#[test]
/// `where` clauses give each parameter's constraints.
fn constraints_of_each_clause() {
    let decl = Decl::new("public void F<A, B>() where A : class, new() where B : struct");
    assert_eq!(
        decl.constraints(),
        vec![
            (
                "A".to_string(),
                vec!["class".to_string(), "new()".to_string()]
            ),
            ("B".to_string(), vec!["struct".to_string()]),
        ]
    );
}

#[test]
/// Variance is read from the type's generic list.
fn variance_of_a_generic_interface() {
    let decl = Decl::new("public interface IStore<in K, out V, T>");
    assert_eq!(
        decl.variance(),
        vec![Some("in".to_string()), Some("out".to_string()), None]
    );
}

#[test]
/// An enum's underlying type defaults to `System.Int32`.
fn underlying_type_of_an_enum() {
    assert_eq!(
        Decl::new("public enum E : byte").underlying(),
        "System.Byte"
    );
    assert_eq!(Decl::new("public enum E").underlying(), "System.Int32");
}

#[test]
/// Accessors take their own keyword or the property's, and `init` is a setter.
fn accessors_of_a_property() {
    let decl = Decl::new("public int X { get; private init; }");
    let expected = (
        Some("public".to_string()),
        Some("private".to_string()),
        true,
    );
    assert_eq!(decl.accessors("public"), expected);
    assert_eq!(
        Decl::new("public int X").accessors("public"),
        (None, None, false)
    );
}

#[test]
/// A value follows the top-level `=`, not a comparison or a lambda arrow.
fn value_after_assignment() {
    assert_eq!(
        Decl::new("public const int L = 1 << 2").value().as_deref(),
        Some("1 << 2")
    );
    assert_eq!(Decl::new("public Func<int> F => x").value(), None);
}

#[test]
/// A delegate's invoke is a method with its parameters and return type.
fn invoke_of_a_delegate() {
    let decl = Decl::new("public delegate int Handler(string name)");
    let (content, ret) = decl.invoke().unwrap();
    assert_eq!(content, "public int Invoke(string name)");
    assert_eq!(ret, "int");
    assert!(Decl::new("public class C").invoke().is_none());
}

#[test]
/// Attributes give the deprecation, the editor hiding, the nullable context and annotations.
fn attributes_of_a_declaration() {
    let text = "[Obsolete(\"use B\", error: true)]\n[EditorBrowsable(EditorBrowsableState.Never)]\n\
                [NullableContext(1)]\n[Flags]\npublic void A()";
    let attrs = Decl::new(text).attributes();
    let deprecated = attrs.deprecation().unwrap();
    assert_eq!(deprecated.message.as_deref(), Some("use B"));
    assert!(deprecated.for_removal);
    assert!(attrs.hidden());
    assert_eq!(attrs.context(), Some(1));
    assert!(attrs.flags());
    assert_eq!(
        attrs.annotations(),
        vec![
            "System.ObsoleteAttribute(use B, true)",
            "System.ComponentModel.EditorBrowsableAttribute(Never)",
            "System.FlagsAttribute",
        ]
    );
}

#[test]
/// A by-reference return keeps `ref` among the modifiers, before the return type.
fn ref_return_is_a_modifier_before_the_type() {
    let decl = Decl::new("public ref int Pick(int[] items)");
    assert!(decl.has("ref"));
    assert_eq!(decl.rest, "int Pick(int[] items)");
}

#[test]
/// A by-value return has no `ref` modifier.
fn by_value_return_has_no_ref_modifier() {
    let decl = Decl::new("public int Plain()");
    assert!(!decl.has("ref"));
}
