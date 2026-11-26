package demo.lib;

/** A public transport interface exposed through the client constructor. */
public interface Transport {
  Response send(String url);
}
