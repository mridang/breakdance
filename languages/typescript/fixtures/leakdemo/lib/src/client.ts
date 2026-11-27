import { Headers } from "dep-lib";
import { Hidden } from "./hidden";
import { Internals } from "./internals";
import { Response } from "./response";
import { Transport } from "./transport";

/** The public entry point. */
export class Client {
  private readonly transport: Transport;

  constructor(transport: Transport) {
    this.transport = transport;
  }

  /** Fine: returns a public type. */
  fetch(): Response {
    this.transport.send("/");
    return new Response();
  }

  /** Returns a type the library marks as internal. */
  peek(): Internals {
    return new Internals();
  }

  /** Leaks a type that is not reachable from the entry point. */
  hidden(): Hidden {
    return new Hidden();
  }

  /** Leaks a type from a dependency. */
  headers(): Headers {
    return new Headers();
  }
}
