"""The file in which a program states its dependencies."""

from __future__ import annotations

import tomllib
from dataclasses import dataclass
from pathlib import Path
from typing import Final, Self

from ekgf.dependency import Dependency
from ekgf.errors import DependencyError

_OWN: Final = "ekgf.toml"
_PYPROJECT: Final = "pyproject.toml"


@dataclass(frozen=True, slots=True)
class DependencyFile:
    """The dependencies in one ``ekgf.toml`` or ``pyproject.toml``."""

    path: Path
    dependencies: tuple[Dependency, ...]

    @classmethod
    def find(cls, directory: Path) -> Self:
        """Read ``ekgf.toml``, or else ``pyproject.toml``, in a directory."""
        for name in (_OWN, _PYPROJECT):
            path = directory / name
            if path.is_file():
                return cls.read(path)
        raise DependencyError(f"{directory} has no {_OWN} and no {_PYPROJECT}")

    @classmethod
    def read(cls, path: Path) -> Self:
        """Read one file and check every dependency in it."""
        try:
            with path.open("rb") as stream:
                content = tomllib.load(stream)
            tables: dict[str, object] = content
            if path.name == _PYPROJECT:
                tables = cls._table(cls._table(content, "tool"), "ekgf")
            stated = cls._table(tables, "dependencies")
            found = [
                Dependency.from_toml(name, value) for name, value in stated.items()
            ]
        except OSError as error:
            raise DependencyError(f"{path}: {error.strerror}") from error
        except ValueError as error:
            raise DependencyError(f"{path}: {error}") from error
        return cls(path, tuple(sorted(found, key=lambda dependency: dependency.name)))

    @staticmethod
    def _table(content: dict[str, object], name: str) -> dict[str, object]:
        table = content.get(name, {})
        if not isinstance(table, dict):
            raise DependencyError(f"{name} must be a table")
        return table
