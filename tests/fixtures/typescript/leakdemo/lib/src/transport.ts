/** Sends requests. */
export interface Transport {
  send(path: string): void;
}
