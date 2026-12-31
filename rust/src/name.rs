use std::{fmt, str::FromStr};

use crate::DependencyError;

/// A publisher and a slug, such as `acme/ontology-loans`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackageName {
    publisher: String,
    slug: String,
}

impl PackageName {
    /// The organisation or person that publishes the package.
    #[must_use]
    pub fn publisher(&self) -> &str {
        &self.publisher
    }

    /// The name of the package within its publisher.
    #[must_use]
    pub fn slug(&self) -> &str {
        &self.slug
    }

    /// Lower-case words and numbers, with single hyphens between them.
    fn is_slug(text: &str) -> bool {
        text.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
    }
}

impl FromStr for PackageName {
    type Err = DependencyError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.split_once('/') {
            Some((publisher, slug)) if Self::is_slug(publisher) && Self::is_slug(slug) => {
                Ok(Self {
                    publisher: publisher.to_owned(),
                    slug: slug.to_owned(),
                })
            }
            _ => Err(DependencyError::Name(text.to_owned())),
        }
    }
}

impl fmt::Display for PackageName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}/{}", self.publisher, self.slug)
    }
}
