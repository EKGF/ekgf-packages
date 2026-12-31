use thiserror::Error;

/// A dependency file, or something in it, is not valid.
#[derive(Debug, Error)]
pub enum DependencyError {
    /// The name isn't a publisher and a slug.
    #[error("`{0}` is not a package name such as acme/ontology-loans")]
    Name(String),
    /// The text isn't a version range.
    #[error("`{0}` is not a version range such as 2.1 or =2.1.0")]
    Range(String),
    /// A dependency is neither text nor a table.
    #[error("expected a version range or a table")]
    Value,
    /// A dependency has a setting that doesn't exist.
    #[error("unknown setting `{0}`")]
    UnknownSetting(String),
    /// A setting isn't text, or is empty.
    #[error("`{0}` must be text")]
    SettingNotText(&'static str),
    /// A dependency has no version range.
    #[error("`version` is missing")]
    NoVersion,
    /// A dependency has both a registry and a path.
    #[error("state a registry or a path, not both")]
    TwoSources,
    /// Something that must be a table isn't.
    #[error("`{0}` must be a table")]
    NotATable(&'static str),
    /// Something is wrong with one dependency.
    #[error("{name}: {error}")]
    In {
        /// The package that the dependency is on.
        name: PackageNameText,
        /// What is wrong.
        error: Box<DependencyError>,
    },
    /// The file isn't valid TOML.
    #[error(transparent)]
    Toml(#[from] toml::de::Error),
}

/// A package name as text, for messages.
pub type PackageNameText = String;
