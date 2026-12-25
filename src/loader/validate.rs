use std::{
    collections::HashSet,
    fmt,
    path::{Path, PathBuf},
};

use indexmap::IndexMap;

use super::{
    Document,
    raw::{Headers, Step, Steps},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    pub path: String,
    pub message: String,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.message)
    }
}

pub fn validate(doc: &Document) -> Result<(), Vec<ValidationError>> {
    let mut v = Validator {
        errors: Vec::new(),
        vars: doc.project.vars.keys().map(String::as_str).collect(),
    };
    v.document(doc);
    if v.errors.is_empty() {
        Ok(())
    } else {
        Err(v.errors)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Reference<'a> {
    Env,
    Var(&'a str),
    Step { step: &'a str, value: &'a str },
}

#[derive(Clone, Copy)]
struct Scope<'a> {
    steps: Option<&'a IndexMap<&'a str, &'a Step>>,
}

struct Validator<'a> {
    errors: Vec<ValidationError>,
    vars: HashSet<&'a str>,
}

impl<'a> Validator<'a> {
    fn error(&mut self, path: impl Into<String>, message: impl Into<String>) {
        self.errors.push(ValidationError {
            path: path.into(),
            message: message.into(),
        });
    }

    fn document(&mut self, doc: &'a Document) {
        let project = &doc.project;
        let root = project.file.parent().unwrap_or(Path::new(""));
        let project_label = label(root, &project.file, "oriole.yml");

        for (name, value) in &project.vars {
            self.template(
                &format!("{project_label}: vars.{name}"),
                value,
                Scope { steps: None },
                false,
            );
        }
        let none = IndexMap::new();
        self.template(
            &format!("{project_label}: environment.base_url"),
            &project.environment.base_url,
            Scope { steps: Some(&none) },
            true,
        );

        // oriole.yml
        let shared: IndexMap<&str, &Step> =
            project.steps.iter().map(|(n, s)| (n.as_str(), s)).collect();
        self.headers(
            &format!("{project_label}: headers"),
            &project.headers,
            Scope {
                steps: Some(&shared),
            },
        );
        self.steps(&project_label, &project.steps, &[&project.headers], &shared);

        // scenarios
        for scenario in &doc.scenarios {
            let scenario_label = label(root, &scenario.file, "scenario");

            for name in scenario.steps.keys() {
                if shared.contains_key(name.as_str()) {
                    self.error(
                        format!("{scenario_label}: steps.{name}"),
                        format!("`{name}` is already defined as a shared step in {project_label}"),
                    );
                }
            }

            let mut visible = shared.clone();
            visible.extend(scenario.steps.iter().map(|(n, s)| (n.as_str(), s)));
            self.headers(
                &format!("{scenario_label}: headers"),
                &scenario.headers,
                Scope {
                    steps: Some(&visible),
                },
            );
            self.steps(
                &scenario_label,
                &scenario.steps,
                &[&project.headers, &scenario.headers],
                &visible,
            );
        }
    }

    /// validate steps
    fn steps(
        &mut self,
        file: &str,
        steps: &'a Steps,
        inherited: &[&'a Headers],
        visible: &IndexMap<&'a str, &'a Step>,
    ) {
        let scope = Scope {
            steps: Some(visible),
        };
        let mut deps: IndexMap<&str, Vec<&str>> = IndexMap::new();

        for (name, step) in steps {
            let at = |field: &str| format!("{file}: steps.{name}.{field}");

            self.template(&at("path"), &step.path, scope, true);
            for (header, value) in &step.headers {
                if let Some(value) = value {
                    self.template(&at(&format!("headers.{header}")), value, scope, true);
                }
            }
            if let Some(body) = &step.body {
                self.yaml_value(&at("body"), body, scope);
            }
            for (value, source) in &step.extract {
                if !is_extract_path(source) {
                    self.error(
                        at(&format!("extract.{value}")),
                        format!("`{source}` must start with `status`, `headers.<name>` or `body`"),
                    );
                }
            }
            for target in &step.after {
                if !visible.contains_key(target.as_str()) {
                    self.error(at("after"), format!("unknown step `{target}`"));
                }
            }

            deps.insert(name, dependencies(step, inherited));
        }

        for cycle in find_cycles(&deps) {
            self.error(
                format!("{file}: steps.{}", cycle[0]),
                format!("dependency cycle: {}", cycle.join(" -> ")),
            );
        }
    }

    fn headers(&mut self, path: &str, headers: &Headers, scope: Scope<'_>) {
        for (name, value) in headers {
            if let Some(value) = value {
                self.template(&format!("{path}.{name}"), value, scope, true);
            }
        }
    }

    fn yaml_value(&mut self, path: &str, value: &serde_yaml::Value, scope: Scope<'_>) {
        use serde_yaml::Value;
        match value {
            Value::String(s) => self.template(path, s, scope, true),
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

    /// validate vars
    fn template(&mut self, path: &str, text: &str, scope: Scope<'_>, allow_vars: bool) {
        let Ok(expressions) = placeholders(text) else {
            self.error(path, "unclosed `{{`");
            return;
        };
        for expression in expressions {
            match parse_reference(expression) {
                Err(message) => self.error(path, message),
                Ok(Reference::Env) => {}
                Ok(Reference::Var(name)) => {
                    if !allow_vars {
                        self.error(
                            path,
                            format!("`{{{{ vars.{name} }}}}` cannot be used here, only `env.*`"),
                        );
                    } else if !self.vars.contains(name) {
                        self.error(path, format!("unknown variable `vars.{name}`"));
                    }
                }
                Ok(Reference::Step { step, value }) => {
                    match scope.steps.and_then(|s| s.get(step)) {
                        None if scope.steps.is_none_or(|s| s.is_empty()) => {
                            self.error(
                                path,
                                format!("`{{{{ {expression} }}}}` cannot be used here"),
                            );
                        }
                        None => self.error(path, format!("unknown step `{step}`")),
                        Some(target) if !target.extract.contains_key(value) => {
                            self.error(path, format!("step `{step}` does not extract `{value}`"))
                        }
                        Some(_) => {}
                    }
                }
            }
        }
    }
}

fn label(root: &Path, file: &Path, fallback: &str) -> String {
    if file.as_os_str().is_empty() {
        return fallback.to_owned();
    }
    file.strip_prefix(root)
        .map_or_else(|_| file.to_path_buf(), PathBuf::from)
        .display()
        .to_string()
}

fn placeholders(text: &str) -> Result<Vec<&str>, ()> {
    let mut expressions = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let after = &rest[start + 2..];
        let end = after.find("}}").ok_or(())?;
        expressions.push(after[..end].trim());
        rest = &after[end + 2..];
    }
    Ok(expressions)
}

fn parse_reference(expression: &str) -> Result<Reference<'_>, String> {
    let invalid = || {
        format!("`{{{{ {expression} }}}}` must be `<step>.<value>`, `vars.<name>` or `env.<NAME>`")
    };
    let (head, rest) = expression.split_once('.').ok_or_else(invalid)?;
    if head.is_empty() || rest.is_empty() || rest.contains('.') {
        return Err(invalid());
    }
    Ok(match head {
        "env" => Reference::Env,
        "vars" => Reference::Var(rest),
        step => Reference::Step { step, value: rest },
    })
}

fn is_extract_path(source: &str) -> bool {
    source == "status"
        || source
            .strip_prefix("headers.")
            .is_some_and(|name| !name.is_empty())
        || source == "body"
        || source.starts_with("body.")
        || source.starts_with("body[")
}

fn dependencies<'a>(step: &'a Step, inherited: &[&'a Headers]) -> Vec<&'a str> {
    let mut texts: Vec<&str> = vec![&step.path];

    let mut headers: IndexMap<&str, Option<&str>> = IndexMap::new();
    for layer in inherited.iter().copied().chain([&step.headers]) {
        for (name, value) in layer {
            headers.insert(name, value.as_deref());
        }
    }
    texts.extend(headers.values().flatten());

    if let Some(body) = &step.body {
        collect_strings(body, &mut texts);
    }

    let mut deps: Vec<&str> = texts
        .into_iter()
        .filter_map(|text| placeholders(text).ok())
        .flatten()
        .filter_map(|expression| match parse_reference(expression) {
            Ok(Reference::Step { step, .. }) => Some(step),
            _ => None,
        })
        .chain(step.after.iter().map(String::as_str))
        .collect();
    deps.sort_unstable();
    deps.dedup();
    deps
}

fn collect_strings<'a>(value: &'a serde_yaml::Value, out: &mut Vec<&'a str>) {
    use serde_yaml::Value;
    match value {
        Value::String(s) => out.push(s),
        Value::Sequence(items) => items.iter().for_each(|item| collect_strings(item, out)),
        Value::Mapping(map) => map.values().for_each(|item| collect_strings(item, out)),
        Value::Tagged(tagged) => collect_strings(&tagged.value, out),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

fn find_cycles<'a>(deps: &IndexMap<&'a str, Vec<&'a str>>) -> Vec<Vec<&'a str>> {
    #[derive(Clone, Copy, PartialEq)]
    enum State {
        Unvisited,
        InProgress,
        Done,
    }

    fn visit<'a>(
        node: &'a str,
        deps: &IndexMap<&'a str, Vec<&'a str>>,
        state: &mut IndexMap<&'a str, State>,
        stack: &mut Vec<&'a str>,
        cycles: &mut Vec<Vec<&'a str>>,
    ) {
        state[node] = State::InProgress;
        stack.push(node);
        for &next in &deps[node] {
            match state.get(next) {
                Some(State::Unvisited) => visit(next, deps, state, stack, cycles),
                Some(State::InProgress) => {
                    let start = stack.iter().position(|&n| n == next).unwrap_or(0);
                    let mut cycle = stack[start..].to_vec();
                    cycle.push(next);
                    cycles.push(cycle);
                }
                Some(State::Done) | None => {}
            }
        }
        stack.pop();
        state[node] = State::Done;
    }

    let mut state: IndexMap<&str, State> = deps.keys().map(|&n| (n, State::Unvisited)).collect();
    let mut cycles = Vec::new();
    for &node in deps.keys() {
        if state[node] == State::Unvisited {
            visit(node, deps, &mut state, &mut Vec::new(), &mut cycles);
        }
    }
    cycles
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loader::{Project, Scenario};

    const PROJECT: &str = r#"
version: 1
name: test
scenarios: ./oriole
environment:
  base_url: https://api.example.com
vars:
  email: user@example.com
headers:
  Authorization: Bearer {{ sign_in.token }}
steps:
  sign_in:
    post: /login
    headers:
      Authorization: null
    body:
      email: "{{ vars.email }}"
    extract:
      token: body.token
"#;

    fn doc(project: &str, scenarios: &[&str]) -> Document {
        let mut project: Project = serde_yaml::from_str(project).unwrap();
        project.file = PathBuf::from("/p/oriole.yml");
        let scenarios = scenarios
            .iter()
            .enumerate()
            .map(|(i, yaml)| {
                let mut scenario: Scenario = serde_yaml::from_str(yaml).unwrap();
                scenario.file = PathBuf::from(format!("/p/oriole/s{i}.yml"));
                scenario
            })
            .collect();
        Document { project, scenarios }
    }

    fn errors(scenario: &str) -> Vec<String> {
        match validate(&doc(PROJECT, &[scenario])) {
            Ok(()) => vec![],
            Err(errors) => errors.iter().map(ToString::to_string).collect(),
        }
    }

    #[test]
    fn valid_scenario_has_no_errors() {
        let yaml = r#"
name: s
steps:
  create:
    post: /posts
    body:
      tags: ["{{ vars.email }}"]
    extract:
      id: body.data.id
  read:
    get: /posts/{{ create.id }}
  delete:
    delete: /posts/{{ create.id }}
    after: [read]
"#;
        assert_eq!(errors(yaml), Vec::<String>::new());
    }

    #[test]
    fn steps_can_reference_later_written_steps() {
        let yaml = "name: s\nsteps:\n  b:\n    get: /b/{{ a.id }}\n  a:\n    get: /a\n    extract:\n      id: body.id\n";
        assert_eq!(errors(yaml), Vec::<String>::new());
    }

    #[test]
    fn reports_unknown_step_value_and_variable() {
        let yaml = r#"
name: s
steps:
  a:
    get: /a
    extract:
      id: body.id
  b:
    get: /b/{{ missing.id }}/{{ a.slug }}/{{ vars.nope }}
"#;
        assert_eq!(
            errors(yaml),
            [
                "oriole/s0.yml: steps.b.path: unknown step `missing`",
                "oriole/s0.yml: steps.b.path: step `a` does not extract `slug`",
                "oriole/s0.yml: steps.b.path: unknown variable `vars.nope`",
            ]
        );
    }

    #[test]
    fn reports_malformed_expressions() {
        let yaml = "name: s\nsteps:\n  a:\n    get: /a/{{ id }}\n  b:\n    get: /b/{{ a.id\n";
        assert_eq!(
            errors(yaml),
            [
                "oriole/s0.yml: steps.a.path: `{{ id }}` must be `<step>.<value>`, `vars.<name>` or `env.<NAME>`",
                "oriole/s0.yml: steps.b.path: unclosed `{{`",
            ]
        );
    }

    #[test]
    fn reports_nested_body_location() {
        let yaml = "name: s\nsteps:\n  a:\n    post: /a\n    body:\n      items:\n        - id: \"{{ x.id }}\"\n";
        assert_eq!(
            errors(yaml),
            ["oriole/s0.yml: steps.a.body.items[0].id: unknown step `x`"]
        );
    }

    #[test]
    fn reports_bad_extract_path_and_unknown_after() {
        let yaml = "name: s\nsteps:\n  a:\n    get: /a\n    extract:\n      id: data.id\n    after: [ghost]\n";
        assert_eq!(
            errors(yaml),
            [
                "oriole/s0.yml: steps.a.extract.id: `data.id` must start with `status`, `headers.<name>` or `body`",
                "oriole/s0.yml: steps.a.after: unknown step `ghost`",
            ]
        );
    }

    #[test]
    fn reports_name_clash_with_shared_step() {
        let yaml =
            "name: s\nsteps:\n  sign_in:\n    get: /x\n    headers:\n      Authorization: null\n";
        assert_eq!(
            errors(yaml),
            [
                "oriole/s0.yml: steps.sign_in: `sign_in` is already defined as a shared step in oriole.yml"
            ]
        );
    }

    #[test]
    fn reports_cycles() {
        let yaml = r#"
name: s
steps:
  a:
    get: /a/{{ b.id }}
    extract:
      id: body.id
  b:
    get: /b
    after: [a]
    extract:
      id: body.id
"#;
        assert_eq!(
            errors(yaml),
            ["oriole/s0.yml: steps.a: dependency cycle: a -> b -> a"]
        );
    }

    #[test]
    fn inherited_header_creates_dependency() {
        let project = PROJECT.replace("    headers:\n      Authorization: null\n", "");
        let result = validate(&doc(&project, &[]));
        let errors: Vec<_> = result
            .unwrap_err()
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            errors,
            ["oriole.yml: steps.sign_in: dependency cycle: sign_in -> sign_in"]
        );
    }

    #[test]
    fn scenario_header_cannot_be_used_by_shared_steps_scope() {
        let project = PROJECT.replace(
            "Authorization: Bearer {{ sign_in.token }}",
            "Authorization: Bearer {{ create.token }}",
        );
        let result = validate(&doc(&project, &[]));
        let errors: Vec<_> = result
            .unwrap_err()
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            errors,
            ["oriole.yml: headers.Authorization: unknown step `create`"]
        );
    }

    #[test]
    fn vars_can_only_use_env() {
        let project = PROJECT.replace(
            "  email: user@example.com\n",
            "  email: user@example.com\n  password: \"{{ env.PASSWORD }}\"\n  other: \"{{ vars.email }}\"\n",
        );
        let result = validate(&doc(&project, &[]));
        let errors: Vec<_> = result
            .unwrap_err()
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            errors,
            ["oriole.yml: vars.other: `{{ vars.email }}` cannot be used here, only `env.*`"]
        );
    }

    #[test]
    fn parse_reference_kinds() {
        assert_eq!(parse_reference("env.API_KEY"), Ok(Reference::Env));
        assert_eq!(parse_reference("vars.email"), Ok(Reference::Var("email")));
        assert_eq!(
            parse_reference("create_post.id"),
            Ok(Reference::Step {
                step: "create_post",
                value: "id"
            })
        );
        assert!(parse_reference("id").is_err());
        assert!(parse_reference("a.b.c").is_err());
    }
}
