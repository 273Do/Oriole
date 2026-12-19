#[expect(dead_code, reason = "runner / UI から使うまでの一時措置")]
mod raw;
mod validate;

use std::{
    fmt, fs, io,
    path::{Path, PathBuf},
};

pub use raw::Document;
pub use validate::ValidationError;

#[derive(Debug)]
pub enum LoadError {
    Io { path: PathBuf, source: io::Error },
    Parse(serde_yaml::Error),
    Invalid(Vec<ValidationError>),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "failed to read {}: {source}", path.display()),
            Self::Parse(e) => write!(f, "failed to parse YAML: {e}"),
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
            Self::Parse(e) => Some(e),
            Self::Invalid(_) => None,
        }
    }
}

pub fn load(path: impl AsRef<Path>) -> Result<Document, LoadError> {
    let path = path.as_ref();
    let text = fs::read_to_string(path).map_err(|source| LoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    parse(&text)
}

pub fn parse(text: &str) -> Result<Document, LoadError> {
    let doc: Document = serde_yaml::from_str(text).map_err(LoadError::Parse)?;
    validate::validate(&doc).map_err(LoadError::Invalid)?;
    Ok(doc)
}

#[cfg(test)]
pub fn test_document() -> Document {
    parse(
        r#"
version: 1
name: test
environment:
  base_url: https://api.example.com
scenarios:
  - name: s
    workflows:
      - name: w
        steps:
          - name: ping
            request: { method: GET, url: /ping }
"#,
    )
    .expect("test document must be valid")
}
