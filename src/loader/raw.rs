use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct Document {
    pub version: u32,
    pub name: String,
    pub environment: Environment,
    pub variables: HashMap<String, String>,
    pub scenarios: Vec<Scenario>,
}

#[derive(Debug, Deserialize)]
pub struct Scenario {
    pub name: String,
    pub description: Option<String>,
    pub workflows: Vec<Workflow>,
}

#[derive(Debug, Deserialize)]
pub struct Workflow {
    pub name: String,
    pub description: Option<String>,
    pub steps: Vec<Step>,
}

#[derive(Debug, Deserialize)]
pub struct Step {
    pub name: String,
    pub description: Option<String>,
    pub request: Request,
    #[serde(default)]
    pub extract: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct Environment {
    pub base_url: String,
    pub timeout: Option<String>,
    #[serde(default)]
    pub headers: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct Request {
    pub method: String,
    pub url: String,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    pub body: Option<serde_yaml::Value>,
}
