use std::{fmt, str::FromStr};

use semver::{Version, VersionReq};

use crate::DependencyError;

/// The versions that a dependency allows: `2.1` for compatible versions, or
/// `=2.1.0` for one version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionRange {
    text: String,
    requirement: VersionReq,
}

impl VersionRange {
    /// Tells whether a version is in this range.
    #[must_use]
    pub fn allows(&self, version: &Version) -> bool {
        self.requirement.matches(version)
    }
}

impl FromStr for VersionRange {
    type Err = DependencyError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let wrong = || DependencyError::Range(text.to_owned());
        let numbers = text.strip_prefix('=').unwrap_or(text);
        let starts_with_number = numbers.starts_with(|first: char| first.is_ascii_digit());
        if !starts_with_number || !numbers.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
            return Err(wrong());
        }
        if numbers.len() < text.len() && Version::parse(numbers).is_err() {
            return Err(wrong());
        }
        let requirement = VersionReq::parse(text).map_err(|_| wrong())?;
        Ok(Self {
            text: text.to_owned(),
            requirement,
        })
    }
}

impl fmt::Display for VersionRange {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}
