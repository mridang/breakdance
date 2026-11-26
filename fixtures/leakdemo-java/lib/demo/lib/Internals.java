package demo.lib;

/** Package-private on purpose: leaks through Client#peek. */
class Internals {
  int secret;
}
