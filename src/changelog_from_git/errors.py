"""Error types for changelog-from-git."""

from __future__ import annotations


class ChangelogError(Exception):
    """Fatal, user-facing error. The CLI reports it and exits with code 2."""
