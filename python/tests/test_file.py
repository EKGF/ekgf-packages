from pathlib import Path

import pytest

from ekgf import DependencyError, DependencyFile
from ekgf.cli import main


def write(directory: Path, name: str, text: str) -> Path:
    path = directory / name
    path.write_text(text, encoding="utf-8")
    return path


def test_own_file(tmp_path: Path) -> None:
    write(
        tmp_path,
        "ekgf.toml",
        """
        [dependencies]
        "globex/taxonomy-currencies" = "=2026.4.0"
        "acme/ontology-loans" = { version = "2.1", registry = "acme" }
        "acme/ontology-customers" = { version = "1.2", path = "../customers" }
        [registries]
        acme = "https://packages.acme.example"
        """,
    )
    file = DependencyFile.find(tmp_path)
    assert [str(dependency) for dependency in file.dependencies] == [
        "acme/ontology-customers 1.2",
        "acme/ontology-loans 2.1",
        "globex/taxonomy-currencies =2026.4.0",
    ]
    assert file.dependencies[1].registry == "acme"
    assert str(file.dependencies[0].path) == "../customers"


def test_pyproject(tmp_path: Path) -> None:
    text = '[tool.ekgf.dependencies]\n"acme/ontology-loans" = "2.1"\n'
    path = write(tmp_path, "pyproject.toml", text)
    assert len(DependencyFile.read(path).dependencies) == 1


def test_pyproject_without_dependencies(tmp_path: Path) -> None:
    path = write(tmp_path, "pyproject.toml", '[project]\nname = "x"\n')
    assert DependencyFile.read(path).dependencies == ()


def test_own_file_comes_first(tmp_path: Path) -> None:
    write(tmp_path, "pyproject.toml", "")
    own = write(tmp_path, "ekgf.toml", "")
    assert DependencyFile.find(tmp_path).path == own


@pytest.mark.parametrize(
    ("line", "message"),
    [
        ('"loans" = "2.1"', "package name"),
        ('"Acme/loans" = "2.1"', "package name"),
        ('"acme/loans" = "latest"', "version range"),
        ('"acme/loans" = 2', "expected a version range"),
        ('"acme/loans" = { registry = "acme" }', "version is missing"),
        ('"acme/loans" = { version = "2", branch = "x" }', "unknown setting branch"),
        ('"acme/loans" = { version = "2", path = 1 }', "path must be text"),
        ('"acme/loans" = { version = "2", path = "x", registry = "y" }', "not both"),
        ('"acme/loans" =', "Invalid value"),
    ],
)
def test_wrong_dependency(tmp_path: Path, line: str, message: str) -> None:
    path = write(tmp_path, "ekgf.toml", f"[dependencies]\n{line}\n")
    with pytest.raises(DependencyError, match=message) as caught:
        DependencyFile.read(path)
    assert str(path) in str(caught.value)


def test_command(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    path = write(tmp_path, "ekgf.toml", '[dependencies]\n"acme/loans" = "2"\n')
    assert main(["check", str(tmp_path)]) == 0
    assert capsys.readouterr().out == f"{path}: 1 dependency\n  acme/loans 2\n"
    assert main(["check", str(tmp_path / "missing.toml")]) == 1
    assert "missing.toml" in capsys.readouterr().err
