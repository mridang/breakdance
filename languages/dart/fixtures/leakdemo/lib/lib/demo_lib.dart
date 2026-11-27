import 'package:dep/dep.dart';

import 'src/hidden.dart';

/// Public interface exposed through the client constructor.
abstract interface class Transport {
  Future<Response> send(String path);
}

/// A public response (fine to expose).
class Response {
  int status() => 200;
}

/// Library-private on purpose: leaks through Client.peek.
class _Internals {
  final int secret = 1;
}

/// Public client with one internal leak (peek and hidden), one external leak (headers) and one
/// exposed interface (the constructor).
class Client {
  final Transport _transport;

  Client(Transport transport) : _transport = transport;

  Response fetch() => Response();

  _Internals peek() => _Internals();

  Hidden hidden() => Hidden();

  Headers headers() => Headers();
}
