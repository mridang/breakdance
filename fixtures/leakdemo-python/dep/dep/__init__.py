"""Dependency package: its Headers type is exposed by the public API (external leak)."""


class Headers:
    """Dependency type."""

    def __init__(self) -> None:
        self.items: dict[str, str] = {}
