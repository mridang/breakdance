namespace Dep
{
    /// <summary>A dependency type that must not leak through the library API.</summary>
    public class Headers
    {
        public string Get(string name) => null;
    }
}
