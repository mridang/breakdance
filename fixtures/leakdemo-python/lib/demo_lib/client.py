"""Public client with one internal leak, one external leak and one exposed interface."""

from typing import Protocol

from dep import Headers

from demo_lib._impl import _Internals


class Response:
    """Public result type (fine)."""

    status: int = 200


class Transport(Protocol):
    """Public interface the caller must implement (exposed interface)."""

    def send(self, path: str) -> Response: ...


class Client:
    """Public entry point."""

    def __init__(self, t: Transport) -> None:
        self._t = t

    def fetch(self) -> Response:
        """Public type (fine)."""
        return Response()

    def peek(self) -> _Internals:
        """Leaks an underscore-private type."""
        return _Internals()

    def headers(self) -> Headers:
        """Leaks a type from a dependency."""
        return Headers()
