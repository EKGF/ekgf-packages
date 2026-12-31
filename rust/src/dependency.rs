use std::{fmt, path::PathBuf};

use toml::{Table, Value};

use crate::{DependencyError, PackageName, VersionRange};

/// The name of a registry, as stated under `[registries]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryName(String);

impl fmt::Display for RegistryName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Where a package comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// The registry that is used when none is named.
    Default,
    /// A named registry.
    Registry(RegistryName),
    /// A directory, relative to the dependency file.
    Path(PathBuf),
}

/// A package, the versions that are allowed, and where it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    name: PackageName,
    range: VersionRange,
    source: Source,
}

impl Dependency {
    /// The package.
    #[must_use]
    pub fn name(&self) -> &PackageName {
        &self.name
    }

    /// The versions that are allowed.
    #[must_use]
    pub fn range(&self) -> &VersionRange {
        &self.range
    }

    /// Where the package comes from.
    #[must_use]
    pub fn source(&self) -> &Source {
        &self.source
    }

    pub(crate) fn from_toml(name: &str, value: &Value) -> Result<Self, DependencyError> {
        let name: PackageName = name.parse()?;
        let stated = match value {
            Value::String(range) => range.parse().map(|range| (range, Source::Default)),
            Value::Table(table) => Self::from_table(table),
            _ => Err(DependencyError::Value),
        };
        match stated {
            Ok((range, source)) => Ok(Self {
                name,
                range,
                source,
            }),
            Err(error) => Err(DependencyError::In {
                name: name.to_string(),
                error: Box::new(error),
            }),
        }
    }

    fn from_table(table: &Table) -> Result<(VersionRange, Source), DependencyError> {
        const SETTINGS: [&str; 3] = ["version", "registry", "path"];
        if let Some(unknown) = table.keys().find(|key| !SETTINGS.contains(&key.as_str())) {
            return Err(DependencyError::UnknownSetting(unknown.clone()));
        }
        let range = Self::text(table, "version")?.ok_or(DependencyError::NoVersion)?;
        let source = match (Self::text(table, "registry")?, Self::text(table, "path")?) {
            (Some(_), Some(_)) => return Err(DependencyError::TwoSources),
            (Some(registry), None) => Source::Registry(RegistryName(registry.to_owned())),
            (None, Some(path)) => Source::Path(PathBuf::from(path)),
            (None, None) => Source::Default,
        };
        Ok((range.parse()?, source))
    }

    fn text<'a>(table: &'a Table, key: &'static str) -> Result<Option<&'a str>, DependencyError> {
        match table.get(key) {
            None => Ok(None),
            Some(Value::String(text)) if !text.is_empty() => Ok(Some(text)),
            Some(_) => Err(DependencyError::SettingNotText(key)),
        }
    }
}

impl fmt::Display for Dependency {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.name, self.range)
    }
}
