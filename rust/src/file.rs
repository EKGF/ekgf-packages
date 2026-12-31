use toml::{Table, Value};

use crate::{Dependency, DependencyError};

/// The files in which dependencies can be stated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// `ekgf.toml`, the file of its own.
    Ekgf,
    /// `Cargo.toml`, of a Rust program.
    Cargo,
    /// `pyproject.toml`, of a Python program.
    Pyproject,
}

impl FileKind {
    /// All kinds, in the order in which they are looked for.
    pub const ALL: [Self; 3] = [Self::Ekgf, Self::Cargo, Self::Pyproject];

    /// The name that a file of this kind has.
    #[must_use]
    pub const fn file_name(self) -> &'static str {
        match self {
            Self::Ekgf => "ekgf.toml",
            Self::Cargo => "Cargo.toml",
            Self::Pyproject => "pyproject.toml",
        }
    }

    /// The kind of a file with this name. Any other name is read as `ekgf.toml`.
    #[must_use]
    pub fn of(file_name: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|kind| kind.file_name() == file_name)
            .unwrap_or(Self::Ekgf)
    }

    const fn tables(self) -> &'static [&'static str] {
        match self {
            Self::Ekgf => &["dependencies"],
            Self::Cargo => &["package", "metadata", "ekgf", "dependencies"],
            Self::Pyproject => &["tool", "ekgf", "dependencies"],
        }
    }
}

/// The dependencies that are stated in one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DependencyFile {
    dependencies: Vec<Dependency>,
}

impl DependencyFile {
    /// Reads the content of a file and checks every dependency in it.
    ///
    /// # Errors
    ///
    /// Returns what is wrong, if the content isn't valid.
    pub fn parse(kind: FileKind, content: &str) -> Result<Self, DependencyError> {
        let document: Table = content.parse()?;
        let mut table = &document;
        for name in kind.tables() {
            match table.get(*name) {
                None => return Ok(Self::new(Vec::new())),
                Some(Value::Table(inner)) => table = inner,
                Some(_) => return Err(DependencyError::NotATable(name)),
            }
        }
        table
            .iter()
            .map(|(name, value)| Dependency::from_toml(name, value))
            .collect::<Result<_, _>>()
            .map(Self::new)
    }

    fn new(mut dependencies: Vec<Dependency>) -> Self {
        dependencies.sort_by(|left, right| left.name().cmp(right.name()));
        Self { dependencies }
    }

    /// The dependencies, sorted by name.
    #[must_use]
    pub fn dependencies(&self) -> &[Dependency] {
        &self.dependencies
    }
}
