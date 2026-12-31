//! Reads dependency files through the public interface.

use ekgf::{DependencyFile, FileKind, Source, VersionRange};

fn lines(kind: FileKind, content: &str) -> Vec<String> {
    let file = DependencyFile::parse(kind, content).expect("valid content");
    file.dependencies()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn own_file() {
    let content = r#"
        [dependencies]
        "globex/taxonomy-currencies" = "=2026.4.0"
        "acme/ontology-loans" = { version = "2.1", registry = "acme" }
        "acme/ontology-customers" = { version = "1.2", path = "../customers" }
        [registries]
        acme = "https://packages.acme.example"
    "#;
    assert_eq!(
        lines(FileKind::Ekgf, content),
        [
            "acme/ontology-customers 1.2",
            "acme/ontology-loans 2.1",
            "globex/taxonomy-currencies =2026.4.0",
        ]
    );
    let file = DependencyFile::parse(FileKind::Ekgf, content).expect("valid content");
    assert_eq!(
        file.dependencies()[0].source(),
        &Source::Path("../customers".into())
    );
    assert!(
        matches!(file.dependencies()[1].source(), Source::Registry(name) if name.to_string() == "acme")
    );
}

#[test]
fn files_of_programs() {
    let one = "\"acme/loans\" = \"2\"\n";
    let cargo = format!("[package.metadata.ekgf.dependencies]\n{one}");
    let python = format!("[tool.ekgf.dependencies]\n{one}");
    assert_eq!(lines(FileKind::Cargo, &cargo), ["acme/loans 2"]);
    assert_eq!(lines(FileKind::Pyproject, &python), ["acme/loans 2"]);
    assert_eq!(lines(FileKind::Cargo, "[package]\nname = \"x\"\n"), [""; 0]);
    assert_eq!(
        lines(FileKind::Cargo, "[dependencies]\nserde = \"1\"\n"),
        [""; 0]
    );
}

#[test]
fn ranges() {
    for (text, inside, outside) in [
        ("2", vec!["2.0.0", "2.9.9"], vec!["1.9.9", "3.0.0"]),
        ("2.1", vec!["2.1.0", "2.10.0"], vec!["2.0.9", "3.0.0"]),
        ("2.1.3", vec!["2.1.3", "2.2.0"], vec!["2.1.2", "3.0.0"]),
        ("0", vec!["0.0.0", "0.9.0"], vec!["1.0.0"]),
        ("0.0", vec!["0.0.0", "0.0.9"], vec!["0.1.0"]),
        ("0.3", vec!["0.3.0", "0.3.9"], vec!["0.2.9", "0.4.0"]),
        ("0.0.3", vec!["0.0.3"], vec!["0.0.2", "0.0.4"]),
        ("=2026.4.0", vec!["2026.4.0"], vec!["2026.3.9", "2026.4.1"]),
    ] {
        let range: VersionRange = text.parse().expect(text);
        let allows = |version: &&str| range.allows(&version.parse().expect("a version"));
        assert!(inside.iter().all(allows), "{text}");
        assert!(!outside.iter().any(allows), "{text}");
        assert_eq!(range.to_string(), text);
    }
    for text in [
        "",
        "v2",
        "2.",
        "02.1",
        "2.1.0.0",
        "=2.1",
        ">=2",
        "2.1.0-rc.1",
        "2.*",
        " 2",
        "^2",
        "२",
    ] {
        assert!(text.parse::<VersionRange>().is_err(), "{text:?}");
    }
}

#[test]
fn wrong_dependencies() {
    for (line, message) in [
        (r#""loans" = "2.1""#, "package name"),
        (r#""Acme/loans" = "2.1""#, "package name"),
        (
            r#""acme/loans" = "latest""#,
            "acme/loans: `latest` is not a version range",
        ),
        (r#""acme/loans" = 2"#, "expected a version range"),
        (
            r#""acme/loans" = { registry = "acme" }"#,
            "`version` is missing",
        ),
        (
            r#""acme/loans" = { version = "2", branch = "x" }"#,
            "unknown setting `branch`",
        ),
        (
            r#""acme/loans" = { version = "2", path = 1 }"#,
            "`path` must be text",
        ),
        (
            r#""acme/loans" = { version = "2", path = "x", registry = "y" }"#,
            "not both",
        ),
        (r#""acme/loans" ="#, "TOML parse error"),
    ] {
        let content = format!("[dependencies]\n{line}\n");
        let error = DependencyFile::parse(FileKind::Ekgf, &content).expect_err(line);
        assert!(error.to_string().contains(message), "{line}: {error}");
    }
    let error = DependencyFile::parse(FileKind::Ekgf, "dependencies = 1").expect_err("no table");
    assert_eq!(error.to_string(), "`dependencies` must be a table");
}
