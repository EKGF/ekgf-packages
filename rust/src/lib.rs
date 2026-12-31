#![doc = include_str!("../README.md")]

mod dependency;
mod error;
mod file;
mod name;
mod range;

pub use dependency::{Dependency, RegistryName, Source};
pub use error::DependencyError;
pub use file::{DependencyFile, FileKind};
pub use name::PackageName;
pub use range::VersionRange;
