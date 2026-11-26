package demo.lib;

import dep.Headers;

/** Public client with one internal leak and one external leak. */
public class Client {
  public Client(Transport transport) {}

  public Response fetch() { return new Response(); }

  public Internals peek() { return new Internals(); }

  public Headers headers() { return new Headers(); }
}
