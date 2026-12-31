"""Dependencies of a program on versioned EKGF packages."""

from ekgf.dependency import Dependency, PackageName
from ekgf.errors import DependencyError
from ekgf.file import DependencyFile
from ekgf.version import Version, VersionRange

__all__ = [
    "Dependency",
    "DependencyError",
    "DependencyFile",
    "PackageName",
    "Version",
    "VersionRange",
]
