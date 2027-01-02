#[expect(dead_code, reason = "runner / UI から使うまでの一時措置")]
mod raw;
mod validate;

use std::{
    fmt, fs, io,
    path::{Path, PathBuf},
};

use serde::de::DeserializeOwned;
use uuid::Uuid;

pub use raw::{Method, Project, Scenario};
pub use validate::ValidationError;

#[derive(Debug)]
pub struct Document {
    pub project: Project,
    pub scenarios: Vec<Scenario>,
}

impl Document {
    pub fn entry_ids(&self) -> impl Iterator<Item = Uuid> + '_ {
        std::iter::once(self.project.id).chain(self.scenarios.iter().map(|s| s.id))
    }
}

#[derive(Debug)]
pub enum LoadError {
    Io {
        path: PathBuf,
        source: io::Error,
    },
    Parse {
        path: PathBuf,
        source: serde_yaml::Error,
    },
    Invalid(Vec<ValidationError>),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "failed to read {}: {source}", path.display()),
            Self::Parse { path, source } => {
                write!(f, "failed to parse {}: {source}", path.display())
            }
            Self::Invalid(errors) => {
                writeln!(f, "found {} validation error(s):", errors.len())?;
                for e in errors {
                    writeln!(f, "  - {e}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Parse { source, .. } => Some(source),
            Self::Invalid(_) => None,
        }
    }
}

pub fn load(path: impl AsRef<Path>) -> Result<Document, LoadError> {
    let path = path.as_ref();
    let mut project: Project = read_yaml(path)?;
    project.file = path.to_path_buf();

    let dir = path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(&project.scenarios);

    let scenarios = scenario_files(&dir)?
        .iter()
        .map(|file| {
            let mut scenario: Scenario = read_yaml(file)?;
            scenario.file = file.clone();
            Ok(scenario)
        })
        .collect::<Result<_, _>>()?;

    let doc = Document { project, scenarios };
    validate::validate(&doc).map_err(LoadError::Invalid)?;
    Ok(doc)
}

fn read_yaml<T: DeserializeOwned>(path: &Path) -> Result<T, LoadError> {
    let text = fs::read_to_string(path).map_err(|source| LoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    serde_yaml::from_str(&text).map_err(|source| LoadError::Parse {
        path: path.to_path_buf(),
        source,
    })
}

fn scenario_files(dir: &Path) -> Result<Vec<PathBuf>, LoadError> {
    let io_error = |source| LoadError::Io {
        path: dir.to_path_buf(),
        source,
    };
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).map_err(io_error)? {
        let path = entry.map_err(io_error)?.path();
        let is_yaml = path
            .extension()
            .is_some_and(|ext| ext == "yml" || ext == "yaml");
        if is_yaml && path.is_file() {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

#[cfg(test)]
pub fn test_document() -> Document {
    let project = serde_yaml::from_str(
        "version: 1\nname: test\nscenarios: ./oriole\nenvironment:\n  base_url: https://api.example.com\n",
    )
    .expect("test project must be valid");
    let scenario = serde_yaml::from_str("name: s\nsteps:\n  ping:\n    get: /ping\n")
        .expect("test scenario must be valid");
    Document {
        project,
        scenarios: vec![scenario],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_project_loads() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/oriole.yml");
        let doc = load(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let names: Vec<_> = doc.scenarios.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            names,
            ["Admin", "Authentication", "Dashboard", "Health", "Posts"]
        );
        assert!(doc.project.steps.contains_key("sign_in"));
    }

    #[test]
    fn missing_scenario_directory_is_an_io_error() {
        let dir = std::env::temp_dir().join(format!("oriole-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("oriole.yml");
        fs::write(
            &path,
            "version: 1\nname: t\nscenarios: ./missing\nenvironment:\n  base_url: https://x\n",
        )
        .unwrap();

        let err = load(&path).unwrap_err();
        fs::remove_dir_all(&dir).unwrap();
        assert!(
            matches!(&err, LoadError::Io { path, .. } if path.ends_with("missing")),
            "{err}"
        );
    }
}
