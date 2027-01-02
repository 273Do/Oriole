use std::{path::PathBuf, time::Duration};

use indexmap::IndexMap;
use serde::Deserialize;
use uuid::Uuid;

pub type Headers = IndexMap<String, Option<String>>;

pub type Steps = IndexMap<String, Step>;

/// `oriole.yml`
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    #[serde(skip, default = "Uuid::new_v4")]
    pub id: Uuid,
    #[serde(skip)]
    pub file: PathBuf,
    pub version: u32,
    pub name: String,
    pub description: Option<String>,
    pub scenarios: PathBuf,
    pub environment: Environment,
    #[serde(default)]
    pub vars: IndexMap<String, String>,
    #[serde(default)]
    pub headers: Headers,
    #[serde(default)]
    pub steps: Steps,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Environment {
    pub base_url: String,
    #[serde(default, with = "humantime_serde")]
    pub timeout: Option<Duration>,
}

/// `scenarios/*.yml`
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    #[serde(skip, default = "Uuid::new_v4")]
    pub id: Uuid,
    #[serde(skip)]
    pub file: PathBuf,
    pub name: String,
    pub description: Option<String>,
    #[serde(default)]
    pub headers: Headers,
    pub steps: Steps,
}

/// ```yaml
/// create_post:
///   post: /posts
///   headers: { ... }
///   body: { ... }
///   extract:
///     id: body.data.id
///     slug: body.data.slug
///   after: [replace_post]
/// ```
#[derive(Debug, Deserialize)]
#[serde(try_from = "StepFields")]
pub struct Step {
    pub id: Uuid,
    pub method: Method,
    pub path: String,
    pub headers: Headers,
    pub body: Option<serde_yaml::Value>,
    pub extract: IndexMap<String, String>,
    pub after: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Head,
    Options,
}

impl Method {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
            Self::Head => "HEAD",
            Self::Options => "OPTIONS",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StepFields {
    get: Option<String>,
    post: Option<String>,
    put: Option<String>,
    patch: Option<String>,
    delete: Option<String>,
    head: Option<String>,
    options: Option<String>,
    #[serde(default)]
    headers: Headers,
    body: Option<serde_yaml::Value>,
    #[serde(default)]
    extract: IndexMap<String, String>,
    #[serde(default)]
    after: Vec<String>,
}

impl TryFrom<StepFields> for Step {
    type Error = String;

    fn try_from(f: StepFields) -> Result<Self, Self::Error> {
        let mut methods = [
            ("get", Method::Get, f.get),
            ("post", Method::Post, f.post),
            ("put", Method::Put, f.put),
            ("patch", Method::Patch, f.patch),
            ("delete", Method::Delete, f.delete),
            ("head", Method::Head, f.head),
            ("options", Method::Options, f.options),
        ]
        .into_iter()
        .filter_map(|(key, method, path)| path.map(|path| (key, method, path)));

        let (key, method, path) = methods.next().ok_or(
            "a step needs one of `get`, `post`, `put`, `patch`, `delete`, `head` or `options`",
        )?;
        if let Some((other, _, _)) = methods.next() {
            return Err(format!(
                "a step can have only one method, found `{key}` and `{other}`"
            ));
        }

        Ok(Self {
            id: Uuid::new_v4(),
            method,
            path,
            headers: f.headers,
            body: f.body,
            extract: f.extract,
            after: f.after,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn scenarios_and_steps_get_unique_ids() {
        let yaml = "name: s\nsteps:\n  a:\n    get: /a\n  b:\n    get: /b\n";
        let first: Scenario = serde_yaml::from_str(yaml).unwrap();
        let second: Scenario = serde_yaml::from_str(yaml).unwrap();

        let ids: HashSet<Uuid> = [&first, &second]
            .into_iter()
            .flat_map(|s| std::iter::once(s.id).chain(s.steps.values().map(|step| step.id)))
            .collect();
        assert_eq!(ids.len(), 6, "every scenario and step needs its own id");
        assert!(!ids.contains(&Uuid::nil()));
    }

    #[test]
    fn id_cannot_be_written_in_yaml() {
        let err = serde_yaml::from_str::<Scenario>("id: x\nname: s\nsteps: {}\n").unwrap_err();
        assert!(err.to_string().contains("unknown field `id`"), "{err}");
    }

    fn step(yaml: &str) -> Result<Step, serde_yaml::Error> {
        serde_yaml::from_str(yaml)
    }

    #[test]
    fn method_key_becomes_method_and_path() {
        let s = step("post: /posts\nextract:\n  id: body.data.id\nafter: [a]\n").unwrap();
        assert_eq!(s.method, Method::Post);
        assert_eq!(s.path, "/posts");
        assert_eq!(s.extract["id"], "body.data.id");
        assert_eq!(s.after, ["a"]);
    }

    #[test]
    fn rejects_step_without_method() {
        let err = step("body: { a: 1 }\n").unwrap_err();
        assert!(err.to_string().contains("a step needs one of"), "{err}");
    }

    #[test]
    fn rejects_step_with_two_methods() {
        let err = step("get: /a\npost: /b\n").unwrap_err();
        assert!(err.to_string().contains("found `get` and `post`"), "{err}");
    }

    #[test]
    fn rejects_unknown_field() {
        let err = step("get: /a\nextarct: { id: body.id }\n").unwrap_err();
        assert!(err.to_string().contains("unknown field `extarct`"), "{err}");
    }

    #[test]
    fn null_header_removes_inherited_one() {
        let s = step("get: /a\nheaders:\n  Authorization: null\n  Accept: text/plain\n").unwrap();
        assert_eq!(s.headers["Authorization"], None);
        assert_eq!(s.headers["Accept"].as_deref(), Some("text/plain"));
    }

    #[test]
    fn steps_keep_written_order() {
        let sc: Scenario = serde_yaml::from_str(
            "name: s\nsteps:\n  b: { get: /b }\n  a: { get: /a }\n  c: { get: /c }\n",
        )
        .unwrap();
        assert_eq!(sc.steps.keys().collect::<Vec<_>>(), ["b", "a", "c"]);
    }

    #[test]
    fn parses_project_timeout() {
        let p: Project = serde_yaml::from_str(
            "version: 1\nname: p\nscenarios: ./oriole\nenvironment:\n  base_url: https://x\n  timeout: 1m 30s\n",
        )
        .unwrap();
        assert_eq!(p.environment.timeout, Some(Duration::from_secs(90)));
    }
}
