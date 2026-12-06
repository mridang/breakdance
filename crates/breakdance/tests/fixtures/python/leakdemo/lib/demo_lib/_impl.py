"""Implementation module: underscore-private by convention."""


class _Internals:
    """Private implementation type (internal leak when exposed)."""

    def __init__(self) -> None:
        self.state = 0
