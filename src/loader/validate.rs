use std::{collections::HashSet, fmt};

use super::raw::{Document, Request};

const ENV_PREFIX: &str = "env.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    pub path: String,
    pub kind: ValidationErrorKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationErrorKind {
    Empty,
    DuplicateName(String),
    UndefinedVariable(String),
    UnclosedPlaceholder,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = &self.path;
        match &self.kind {
            ValidationErrorKind::Empty => write!(f, "{path}: must not be empty"),
            ValidationErrorKind::DuplicateName(name) => {
                write!(f, "{path}: duplicate name `{name}`")
            }
            ValidationErrorKind::UndefinedVariable(name) => {
                write!(f, "{path}: undefined variable `{{{{{name}}}}}`")
            }
            ValidationErrorKind::UnclosedPlaceholder => {
                write!(f, "{path}: unclosed placeholder `{{{{`")
            }
        }
    }
}

pub fn validate(doc: &Document) -> Result<(), Vec<ValidationError>> {
    let mut v = Validator::default();
    v.document(doc);
    if v.errors.is_empty() {
        Ok(())
    } else {
        Err(v.errors)
    }
}

#[derive(Default)]
struct Validator {
    errors: Vec<ValidationError>,
}

impl Validator {
    fn push(&mut self, path: impl Into<String>, kind: ValidationErrorKind) {
        self.errors.push(ValidationError {
            path: path.into(),
            kind,
        });
    }

    fn document(&mut self, doc: &Document) {
        let env_only = HashSet::new();
        for (key, value) in &doc.variables {
            self.template(&format!("variables.{key}"), value, &env_only);
        }

        let globals: HashSet<&str> = doc.variables.keys().map(String::as_str).collect();

        self.template("environment.base_url", &doc.environment.base_url, &globals);
        for (key, value) in &doc.environment.headers {
            self.template(&format!("environment.headers.{key}"), value, &globals);
        }

        if doc.scenarios.is_empty() {
            self.push("scenarios", ValidationErrorKind::Empty);
        }
        self.unique_names("scenarios", doc.scenarios.iter().map(|s| s.name.as_str()));

        for (i, scenario) in doc.scenarios.iter().enumerate() {
            let path = format!("scenarios[{i}]");
            if scenario.workflows.is_empty() {
                self.push(format!("{path}.workflows"), ValidationErrorKind::Empty);
            }
            self.unique_names(
                &format!("{path}.workflows"),
                scenario.workflows.iter().map(|w| w.name.as_str()),
            );

            for (j, workflow) in scenario.workflows.iter().enumerate() {
                let path = format!("{path}.workflows[{j}]");
                if workflow.steps.is_empty() {
                    self.push(format!("{path}.steps"), ValidationErrorKind::Empty);
                }
                self.unique_names(
                    &format!("{path}.steps"),
                    workflow.steps.iter().map(|s| s.name.as_str()),
                );

                let mut scope = globals.clone();
                for (k, step) in workflow.steps.iter().enumerate() {
                    let path = format!("{path}.steps[{k}]");
                    self.request(&format!("{path}.request"), &step.request, &scope);
                    scope.extend(step.extract.keys().map(String::as_str));
                }
            }
        }
    }

    fn request(&mut self, path: &str, req: &Request, scope: &HashSet<&str>) {
        self.template(&format!("{path}.url"), &req.url, scope);
        for (key, value) in &req.headers {
            self.template(&format!("{path}.headers.{key}"), value, scope);
        }
        if let Some(body) = &req.body {
            self.yaml_value(&format!("{path}.body"), body, scope);
        }
    }

    fn yaml_value(&mut self, path: &str, value: &serde_yaml::Value, scope: &HashSet<&str>) {
        use serde_yaml::Value;
        match value {
            Value::String(s) => self.template(path, s, scope),
            Value::Sequence(items) => {
                for (i, item) in items.iter().enumerate() {
                    self.yaml_value(&format!("{path}[{i}]"), item, scope);
                }
            }
            Value::Mapping(map) => {
                for (key, item) in map {
                    let key = key
                        .as_str()
                        .map_or_else(|| format!("{key:?}"), str::to_owned);
                    self.yaml_value(&format!("{path}.{key}"), item, scope);
                }
            }
            Value::Tagged(tagged) => self.yaml_value(path, &tagged.value, scope),
            Value::Null | Value::Bool(_) | Value::Number(_) => {}
        }
    }

    fn template(&mut self, path: &str, text: &str, scope: &HashSet<&str>) {
        match placeholders(text) {
            Ok(names) => {
                for name in names {
                    if !name.starts_with(ENV_PREFIX) && !scope.contains(name) {
                        self.push(
                            path,
                            ValidationErrorKind::UndefinedVariable(name.to_owned()),
                        );
                    }
                }
            }
            Err(()) => self.push(path, ValidationErrorKind::UnclosedPlaceholder),
        }
    }

    fn unique_names<'a>(&mut self, path: &str, names: impl Iterator<Item = &'a str>) {
        let mut seen = HashSet::new();
        for (i, name) in names.enumerate() {
            if !seen.insert(name) {
                self.push(
                    format!("{path}[{i}].name"),
                    ValidationErrorKind::DuplicateName(name.to_owned()),
                );
            }
        }
    }
}

fn placeholders(text: &str) -> Result<Vec<&str>, ()> {
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let after = &rest[start + 2..];
        let end = after.find("}}").ok_or(())?;
        names.push(after[..end].trim());
        rest = &after[end + 2..];
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loader::{LoadError, parse};

    const BASE: &str = r#"
version: 1
name: test
environment:
  base_url: https://api.example.com
variables:
  email: user@example.com
  password: "{{env.PASSWORD}}"
"#;

    fn errors(scenarios: &str) -> Vec<ValidationError> {
        match parse(&format!("{BASE}{scenarios}")) {
            Ok(_) => vec![],
            Err(LoadError::Invalid(errors)) => errors,
            Err(e) => panic!("unexpected error: {e}"),
        }
    }

    fn kinds(scenarios: &str) -> Vec<ValidationErrorKind> {
        errors(scenarios).into_iter().map(|e| e.kind).collect()
    }

    #[test]
    fn extracted_variable_is_usable_in_later_steps() {
        let yaml = r#"
scenarios:
  - name: s
    workflows:
      - name: w
        steps:
          - name: login
            request: { method: POST, url: /login, body: { email: "{{email}}", password: "{{password}}" } }
            extract: { token: $.token }
          - name: me
            request: { method: GET, url: /me, headers: { Authorization: "Bearer {{token}}" } }
"#;
        assert_eq!(errors(yaml), vec![]);
    }

    #[test]
    fn extracted_variable_is_not_usable_before_extraction() {
        let yaml = r#"
scenarios:
  - name: s
    workflows:
      - name: w
        steps:
          - name: me
            request: { method: GET, url: "/users/{{user_id}}" }
          - name: login
            request: { method: POST, url: /login }
            extract: { user_id: $.id }
"#;
        assert_eq!(
            errors(yaml),
            vec![ValidationError {
                path: "scenarios[0].workflows[0].steps[0].request.url".into(),
                kind: ValidationErrorKind::UndefinedVariable("user_id".into()),
            }]
        );
    }

    #[test]
    fn extracted_variable_does_not_leak_to_other_workflows() {
        let yaml = r#"
scenarios:
  - name: s
    workflows:
      - name: w1
        steps:
          - name: login
            request: { method: POST, url: /login }
            extract: { token: $.token }
      - name: w2
        steps:
          - name: me
            request: { method: GET, url: /me, headers: { Authorization: "Bearer {{token}}" } }
"#;
        assert_eq!(
            kinds(yaml),
            vec![ValidationErrorKind::UndefinedVariable("token".into())]
        );
    }

    #[test]
    fn detects_undefined_variable_in_nested_body() {
        let yaml = r#"
scenarios:
  - name: s
    workflows:
      - name: w
        steps:
          - name: post
            request: { method: POST, url: /x, body: { items: [ { id: "{{missing}}" } ] } }
"#;
        assert_eq!(
            errors(yaml)[0].path,
            "scenarios[0].workflows[0].steps[0].request.body.items[0].id"
        );
    }

    #[test]
    fn detects_empty_and_duplicates() {
        let yaml = r#"
scenarios:
  - name: s
    workflows: []
  - name: s
    workflows:
      - name: w
        steps: []
"#;
        assert_eq!(
            kinds(yaml),
            vec![
                ValidationErrorKind::DuplicateName("s".into()),
                ValidationErrorKind::Empty,
                ValidationErrorKind::Empty,
            ]
        );
    }

    #[test]
    fn detects_unclosed_placeholder() {
        let yaml = r#"
scenarios:
  - name: s
    workflows:
      - name: w
        steps:
          - name: me
            request: { method: GET, url: "/users/{{id" }
"#;
        assert_eq!(kinds(yaml), vec![ValidationErrorKind::UnclosedPlaceholder]);
    }

    #[test]
    fn placeholders_extracts_names() {
        assert_eq!(placeholders("a {{ x }} b {{y}}"), Ok(vec!["x", "y"]));
        assert_eq!(placeholders("no vars"), Ok(vec![]));
        assert_eq!(placeholders("{{x"), Err(()));
    }
}
