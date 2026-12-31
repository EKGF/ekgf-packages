# ekgf

A program can depend on an ontology or taxonomy just as it depends on a library.
`ekgf` reads and checks those dependencies.

This is an early version. It doesn't download packages yet, and the format can
still change.

## State the dependencies

In `pyproject.toml`:

```toml
[tool.ekgf.dependencies]
"globex/taxonomy-currencies" = "=2026.4.0"
"acme/ontology-loans" = "2.1"
```

Or, without the `tool.ekgf` prefix, in a file `ekgf.toml`:

```toml
[dependencies]
"globex/taxonomy-currencies" = "=2026.4.0"
"acme/ontology-loans" = { version = "2.1", registry = "acme" }
"acme/ontology-customers" = { version = "1.2", path = "../customers" }

[registries]
acme = "https://packages.acme.example"
```

A version range works as in Cargo:

| Range | Allows |
| --- | --- |
| `"2.1"` | 2.1.0 and every later 2.x |
| `"0.3"` | 0.3.0 and every later 0.3.x |
| `"=2026.4.0"` | Only 2026.4.0 |

## Check them

```console
$ ekgf check
pyproject.toml: 2 dependencies
  acme/ontology-loans 2.1
  globex/taxonomy-currencies =2026.4.0
```

Without a path, `ekgf check` looks for `ekgf.toml` and then `pyproject.toml` in the
current directory. The exit code is 1 if something is wrong.

## Use it from Python

```python
from pathlib import Path

from ekgf import DependencyFile, Version

file = DependencyFile.read(Path("pyproject.toml"))
for dependency in file.dependencies:
    print(dependency.name, dependency.range.allows(Version.parse("2.3.0")))
```

## License

MIT
