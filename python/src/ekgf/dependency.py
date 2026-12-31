"""One dependency on an EKGF package."""

from __future__ import annotations

import re
from dataclasses import dataclass
from pathlib import PurePosixPath
from typing import Self

from ekgf.errors import DependencyError
from ekgf.version import VersionRange

_PART = r"[a-z0-9]+(?:-[a-z0-9]+)*"
_NAME = re.compile(rf"({_PART})/({_PART})", re.ASCII)
_KEYS = frozenset({"version", "registry", "path"})


@dataclass(frozen=True, order=True, slots=True)
class PackageName:
    """A publisher and a slug, such as ``acme/ontology-loans``."""

    publisher: str
    slug: str

    @classmethod
    def parse(cls, text: str) -> Self:
        """Read a package name."""
        match = _NAME.fullmatch(text)
        if match is None:
            raise DependencyError(
                f"{text!r} is not a package name such as acme/ontology-loans"
            )
        return cls(match[1], match[2])

    def __str__(self) -> str:
        """Write the name as it is read."""
        return f"{self.publisher}/{self.slug}"


@dataclass(frozen=True, slots=True)
class Dependency:
    """A package, the versions that are allowed, and where to find it."""

    name: PackageName
    range: VersionRange
    registry: str | None = None
    path: PurePosixPath | None = None

    @classmethod
    def from_toml(cls, name: str, value: object) -> Self:
        """Read one line of a dependency table."""
        package = PackageName.parse(name)
        try:
            if isinstance(value, str):
                return cls(package, VersionRange.parse(value))
            if not isinstance(value, dict):
                raise DependencyError("expected a version range or a table")
            return cls._from_table(package, value)
        except DependencyError as error:
            raise DependencyError(f"{package}: {error}") from error

    @classmethod
    def _from_table(cls, name: PackageName, table: dict[str, object]) -> Self:
        unknown = sorted(table.keys() - _KEYS)
        if unknown:
            raise DependencyError(f"unknown setting {', '.join(unknown)}")
        text: dict[str, str] = {}
        for key, value in table.items():
            if not isinstance(value, str) or not value:
                raise DependencyError(f"{key} must be text")
            text[key] = value
        if "version" not in text:
            raise DependencyError("version is missing")
        if "registry" in text and "path" in text:
            raise DependencyError("state a registry or a path, not both")
        path = text.get("path")
        return cls(
            name,
            VersionRange.parse(text["version"]),
            text.get("registry"),
            None if path is None else PurePosixPath(path),
        )

    def __str__(self) -> str:
        """Write the name and the range."""
        return f"{self.name} {self.range}"
