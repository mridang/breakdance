using Demo.Lib.Internal;

namespace Demo.Lib
{
    /// <summary>Public client with one hidden-type leak and one external leak.</summary>
    public class Client
    {
        public Client(ITransport transport) { }

        public Response Fetch() => new Response();

        public Plumbing Peek() => new Plumbing();

        public Dep.Headers GetHeaders() => new Dep.Headers();

        internal Cache Warm() => new Cache();
    }
}
