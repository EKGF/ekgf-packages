# ekgf

A program can depend on an ontology or taxonomy just as it depends on a library.
`ekgf` reads and checks those dependencies.

This is an early version. It doesn't download packages yet, and the format can
still change.

## State the dependencies

In a file `ekgf.toml`:

```toml
[dependencies]
"globex/taxonomy-currencies" = "=2026.4.0"
"acme/ontology-loans" = { version = "2.1", registry = "acme" }
"acme/ontology-customers" = { version = "1.2", path = "../customers" }

[registries]
acme = "https://packages.acme.example"
```

Or in the file that a program already has, under
`[package.metadata.ekgf.dependencies]` in `Cargo.toml` or
`[tool.ekgf.dependencies]` in `pyproject.toml`.

A version range works as in Cargo. `"2.1"` allows 2.1.0 and every later 2.x, and
`"=2026.4.0"` allows only that version.

## Check them

```console
$ ekgf check
ekgf.toml: 3 dependencies
  acme/ontology-customers 1.2
  acme/ontology-loans 2.1
  globex/taxonomy-currencies =2026.4.0
```

Without a path, `ekgf check` looks in the current directory for `ekgf.toml`, then
`Cargo.toml`, then `pyproject.toml`. The exit code is 1 if something is wrong.

## License

MIT
