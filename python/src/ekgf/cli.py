"""The ``ekgf`` command."""

from __future__ import annotations

import argparse
import sys
from collections.abc import Sequence
from importlib.metadata import version
from pathlib import Path

from ekgf.errors import DependencyError
from ekgf.file import DependencyFile


def main(arguments: Sequence[str] | None = None) -> int:
    """Run the command and return its exit code."""
    parser = argparse.ArgumentParser(
        prog="ekgf", description="Check the dependencies on EKGF packages."
    )
    parser.add_argument(
        "--version", action="version", version=f"ekgf {version('ekgf')}"
    )
    commands = parser.add_subparsers(dest="command", required=True)
    check = commands.add_parser("check", help="read a dependency file and check it")
    check.add_argument(
        "path", nargs="?", type=Path, default=Path(), help="a file or directory"
    )
    path: Path = parser.parse_args(arguments).path
    try:
        file = DependencyFile.find(path) if path.is_dir() else DependencyFile.read(path)
    except DependencyError as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    count = len(file.dependencies)
    print(f"{file.path}: {count} {'dependency' if count == 1 else 'dependencies'}")
    for dependency in file.dependencies:
        print(f"  {dependency}")
    return 0
