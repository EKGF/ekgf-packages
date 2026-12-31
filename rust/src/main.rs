//! The `ekgf` command.

use std::{
    fs, io,
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use ekgf::{DependencyError, DependencyFile, FileKind};
use thiserror::Error;

/// Check the dependencies on EKGF packages.
#[derive(Parser)]
#[command(version)]
struct Arguments {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Read a dependency file and check it.
    Check {
        /// A file or directory.
        #[arg(default_value = ".")]
        path: PathBuf,
    },
}

#[derive(Debug, Error)]
enum CheckError {
    #[error("{0} has no ekgf.toml, Cargo.toml or pyproject.toml")]
    NoFile(PathBuf),
    #[error("{0}: {1}")]
    Unreadable(PathBuf, io::Error),
    #[error("{0}: {1}")]
    Invalid(PathBuf, DependencyError),
}

impl Command {
    fn run(&self) -> Result<(), CheckError> {
        let Self::Check { path } = self;
        let path = Self::find(path)?;
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let content = fs::read_to_string(&path)
            .map_err(|error| CheckError::Unreadable(path.clone(), error))?;
        let file = DependencyFile::parse(FileKind::of(&name), &content)
            .map_err(|error| CheckError::Invalid(path.clone(), error))?;
        let count = file.dependencies().len();
        let noun = if count == 1 {
            "dependency"
        } else {
            "dependencies"
        };
        println!("{}: {count} {noun}", path.display());
        for dependency in file.dependencies() {
            println!("  {dependency}");
        }
        Ok(())
    }

    fn find(path: &Path) -> Result<PathBuf, CheckError> {
        if !path.is_dir() {
            return Ok(path.to_owned());
        }
        // `./ekgf.toml` reads better as `ekgf.toml`.
        let directory = if path == Path::new(".") {
            Path::new("")
        } else {
            path
        };
        FileKind::ALL
            .into_iter()
            .map(|kind| directory.join(kind.file_name()))
            .find(|file| file.is_file())
            .ok_or_else(|| CheckError::NoFile(path.to_owned()))
    }
}

fn main() -> ExitCode {
    match Arguments::parse().command.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
