"""Semantic versions and the ranges that a dependency allows."""

from __future__ import annotations

import re
from dataclasses import dataclass
from typing import Self

from ekgf.errors import DependencyError

_NUMBER = r"(?:0|[1-9][0-9]*)"
_VERSION = re.compile(rf"({_NUMBER})\.({_NUMBER})\.({_NUMBER})", re.ASCII)
_PARTIAL = re.compile(rf"({_NUMBER})(?:\.({_NUMBER})(?:\.({_NUMBER}))?)?", re.ASCII)


@dataclass(frozen=True, order=True, slots=True)
class Version:
    """A released version, such as 2.1.0."""

    major: int
    minor: int
    patch: int

    @classmethod
    def parse(cls, text: str) -> Self:
        """Read a version of exactly three numbers."""
        match = _VERSION.fullmatch(text)
        if match is None:
            raise DependencyError(f"{text!r} is not a version such as 2.1.0")
        return cls(int(match[1]), int(match[2]), int(match[3]))

    def __str__(self) -> str:
        """Write the version as it is read."""
        return f"{self.major}.{self.minor}.{self.patch}"


@dataclass(frozen=True, slots=True)
class VersionRange:
    """The versions from ``lowest`` up to, but not including, ``limit``."""

    text: str
    lowest: Version
    limit: Version

    @classmethod
    def parse(cls, text: str) -> Self:
        """Read ``2.1`` (compatible versions) or ``=2.1.0`` (one version)."""
        if text.startswith("="):
            only = Version.parse(text[1:])
            return cls(text, only, Version(only.major, only.minor, only.patch + 1))
        match = _PARTIAL.fullmatch(text)
        if match is None:
            raise DependencyError(
                f"{text!r} is not a version range such as 2.1 or =2.1.0"
            )
        major, minor, patch = (
            None if part is None else int(part) for part in match.groups()
        )
        lowest = Version(major or 0, minor or 0, patch or 0)
        return cls(text, lowest, cls._next_breaking(lowest, minor, patch))

    @staticmethod
    def _next_breaking(
        lowest: Version, minor: int | None, patch: int | None
    ) -> Version:
        """Before 1.0.0 the first number that isn't zero marks a breaking change."""
        if lowest.major > 0 or minor is None:
            return Version(lowest.major + 1, 0, 0)
        if lowest.minor > 0 or patch is None:
            return Version(0, lowest.minor + 1, 0)
        return Version(0, 0, lowest.patch + 1)

    def allows(self, version: Version) -> bool:
        """Tell whether a version is in this range."""
        return self.lowest <= version < self.limit

    def __str__(self) -> str:
        """Write the range as its author did."""
        return self.text
