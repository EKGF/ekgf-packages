import pytest

from ekgf import DependencyError, Version, VersionRange


@pytest.mark.parametrize(
    ("text", "inside", "outside"),
    [
        ("2", ["2.0.0", "2.9.9"], ["1.9.9", "3.0.0"]),
        ("2.1", ["2.1.0", "2.10.0"], ["2.0.9", "3.0.0"]),
        ("2.1.3", ["2.1.3", "2.2.0"], ["2.1.2", "3.0.0"]),
        ("0", ["0.0.0", "0.9.0"], ["1.0.0"]),
        ("0.0", ["0.0.0", "0.0.9"], ["0.1.0"]),
        ("0.3", ["0.3.0", "0.3.9"], ["0.2.9", "0.4.0"]),
        ("0.0.3", ["0.0.3"], ["0.0.2", "0.0.4"]),
        ("=2026.4.0", ["2026.4.0"], ["2026.3.9", "2026.4.1"]),
    ],
)
def test_range(text: str, inside: list[str], outside: list[str]) -> None:
    versions = VersionRange.parse(text)
    assert all(versions.allows(Version.parse(version)) for version in inside)
    assert not any(versions.allows(Version.parse(version)) for version in outside)
    assert str(versions) == text


@pytest.mark.parametrize(
    "text", ["", "v2", "2.", "02.1", "2.1.0.0", "=2.1", ">=2", "2.1.0-rc.1", "२"]
)
def test_wrong_range(text: str) -> None:
    with pytest.raises(DependencyError):
        VersionRange.parse(text)
