//! Strict manifests and deterministic variable resolution/rendering.
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
pub mod variables;
pub use variables::{resolve, validate_value};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub manifest_version: u32,
    pub template: Metadata,
    #[serde(default)]
    pub variables: Vec<Variable>,
    #[serde(default)]
    pub render: Render,
    #[serde(default)]
    pub hooks: Vec<ruvex_core::Hook>,
    #[serde(default)]
    pub next_steps: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metadata {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub language: String,
    #[serde(default)]
    pub framework: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "project_default")]
    pub default_project_name: String,
    #[serde(default)]
    pub requires_ruvex: Option<String>,
    #[serde(default)]
    pub documentation: Option<String>,
}
fn project_default() -> String {
    "my-project".into()
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Render {
    pub exclude: Vec<String>,
    pub binary: Vec<String>,
    pub include_when: BTreeMap<String, Condition>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variable {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: Kind,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub default: Option<Value>,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub choices: Vec<String>,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub when: Option<Condition>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub variable: String,
    pub equals: Value,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    String,
    Number,
    Boolean,
    Select,
    Multiselect,
    Password,
    Path,
    Email,
    Url,
    #[serde(alias = "confirm")]
    Confirmation,
}

impl Manifest {
    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join("ruvex.toml");
        ruvex_core::paths::reject_symlink(&path)?;
        if std::fs::metadata(&path)
            .context("template manifest not found (expected ruvex.toml)")?
            .len()
            > 256 * 1024
        {
            bail!("manifest exceeds 256 KiB");
        }
        Self::parse(&std::fs::read_to_string(path)?)
    }
    pub fn parse(text: &str) -> Result<Self> {
        let mut value: toml::Value = toml::from_str(text).context("invalid template manifest")?;
        normalize_prd_manifest(&mut value)?;
        let manifest: Self = value.try_into().context("invalid template manifest")?;
        manifest.validate()?;
        Ok(manifest)
    }
    pub fn validate(&self) -> Result<()> {
        if self.manifest_version != 1 {
            bail!("unsupported manifest_version; expected 1");
        }
        ruvex_core::paths::slug(&self.template.id)?;
        ruvex_core::paths::slug(&self.template.default_project_name)?;
        semver::Version::parse(&self.template.version).context("invalid template version")?;
        if let Some(requirement) = &self.template.requires_ruvex {
            if !semver::VersionReq::parse(requirement)?
                .matches(&semver::Version::parse(env!("CARGO_PKG_VERSION"))?)
            {
                bail!("template requires Ruvex {requirement}");
            }
        }
        if self.template.name.is_empty() || self.template.description.is_empty() {
            bail!("template name and description are required");
        }
        if self.variables.len() > 100 {
            bail!("at most 100 variables allowed");
        }
        let mut names = BTreeSet::from(["project_name".to_string()]);
        let identifier = regex::Regex::new("^[a-z][a-z0-9_]{0,63}$")?;
        for var in &self.variables {
            if !identifier.is_match(&var.name) || names.contains(&var.name) {
                bail!("invalid, duplicate or reserved variable name: {}", var.name);
            }
            if let Some(condition) = &var.when {
                if !names.contains(&condition.variable) {
                    bail!("condition must reference an earlier variable");
                }
            }
            names.insert(var.name.clone());
            if matches!(var.kind, Kind::Select | Kind::Multiselect) && var.choices.is_empty() {
                bail!("{} requires choices", var.name);
            }
            if let Some(pattern) = &var.pattern {
                regex::Regex::new(pattern).context("invalid validation pattern")?;
            }
            if let Some(value) = &var.default {
                validate_value(var, value)?;
            }
            if var.kind == Kind::Password && var.default.is_some() {
                bail!("password variables cannot contain stored defaults");
            }
        }
        for (path, rule) in &self.render.include_when {
            ruvex_core::paths::safe_relative(path)?;
            if !names.contains(&rule.variable) {
                bail!("conditional file {path} references an unknown variable");
            }
        }
        for hook in &self.hooks {
            if hook.command.is_empty() || hook.timeout_seconds == 0 || hook.timeout_seconds > 600 {
                bail!("hooks need a command and timeout between 1 and 600 seconds");
            }
        }
        Ok(())
    }
}

/// Normalize the documented table-style manifest without accepting unknown fields.
fn normalize_prd_manifest(value: &mut toml::Value) -> Result<()> {
    use toml::Value as T;
    let root = value
        .as_table_mut()
        .context("manifest must be a TOML table")?;
    let legacy = root.get("variables").is_some_and(T::is_table)
        || root.get("project").is_some()
        || root
            .get("template")
            .and_then(T::as_table)
            .is_some_and(|t| t.contains_key("display_name"));
    if !legacy {
        return Ok(());
    }
    root.entry("manifest_version").or_insert(T::Integer(1));
    let project = root.remove("project");
    let variables = if root.get("variables").is_some_and(T::is_table) {
        root.remove("variables")
    } else {
        None
    };
    let template = root
        .get_mut("template")
        .and_then(T::as_table_mut)
        .context("missing [template]")?;
    if let Some(display) = template.remove("display_name") {
        if template.contains_key("id") {
            bail!("display_name cannot be combined with template.id; use the canonical format");
        }
        let id = template
            .insert("name".into(), display)
            .context("template.name is required")?;
        template.insert("id".into(), id);
    }
    if let Some(project) = project {
        let mut project = project
            .as_table()
            .context("project must be a table")?
            .clone();
        if let Some(default) = project.remove("default_name") {
            if template
                .insert("default_project_name".into(), default)
                .is_some()
            {
                bail!("duplicate project default name");
            }
        }
        if !project.is_empty() {
            bail!(
                "unsupported project fields: {}",
                project.keys().cloned().collect::<Vec<_>>().join(", ")
            );
        }
    }
    if let Some(T::Table(mut table)) = variables {
        if let Some(project_name) = table.remove("project_name") {
            let mut fields = project_name
                .as_table()
                .context("project_name must be a variable table")?
                .clone();
            if fields.remove("type") != Some(T::String("string".into())) {
                bail!("project_name must have type string");
            }
            if let Some(required) = fields.remove("required") {
                if required.as_bool().is_none() {
                    bail!("project_name.required must be boolean");
                }
            }
            if let Some(prompt) = fields.remove("prompt") {
                if prompt.as_str().is_none() {
                    bail!("project_name.prompt must be a string");
                }
            }
            if let Some(default) = fields.remove("default") {
                if template
                    .insert("default_project_name".into(), default)
                    .is_some()
                {
                    bail!("duplicate project default name");
                }
            }
            if !fields.is_empty() {
                bail!(
                    "unsupported project_name constraints; project names use the Ruvex slug rule"
                );
            }
        }
        let mut variables = Vec::new();
        for (name, field) in table {
            let mut field = field
                .as_table()
                .context("each variable must be a table")?
                .clone();
            if field.insert("name".into(), T::String(name)).is_some() {
                bail!("table-style variable may not specify name");
            }
            for (old, new) in [("prompt", "description"), ("options", "choices")] {
                if let Some(value) = field.remove(old) {
                    if field.insert(new.into(), value).is_some() {
                        bail!("duplicate variable field: {new}");
                    }
                }
            }
            variables.push(T::Table(field));
        }
        root.insert("variables".into(), T::Array(variables));
    }
    if let Some(render) = root.get_mut("render").and_then(T::as_table_mut) {
        if let Some(engine) = render.remove("engine") {
            if engine.as_str() != Some("minijinja") {
                bail!("only the minijinja render engine is supported");
            }
        }
    }
    if root.get("hooks").is_some_and(T::is_table) {
        let mut hooks = root
            .remove("hooks")
            .and_then(|v| v.as_table().cloned())
            .context("invalid hooks")?;
        let post = hooks.remove("post_generate").unwrap_or(T::Array(vec![]));
        if !hooks.is_empty() {
            bail!("unsupported hooks fields");
        }
        if !post.is_array() {
            bail!("hooks.post_generate must be an array of structured hook objects");
        }
        root.insert("hooks".into(), post);
    }
    Ok(())
}
pub fn render(text: &str, values: &BTreeMap<String, Value>) -> Result<String> {
    let mut env = minijinja::Environment::new();
    env.set_undefined_behavior(minijinja::UndefinedBehavior::Strict);
    env.set_fuel(Some(1_000_000));
    env.render_str(text, values)
        .context("template rendering failed")
}

#[cfg(test)]
mod manifest_tests {
    use super::*;
    const PRD: &str = r#"
[template]
name = "nestjs-api"
display_name = "NestJS REST API"
description = "NestJS starter"
version = "1.0.0"
language = "typescript"
[project]
default_name = "my-api"
[variables.project_name]
type = "string"
prompt = "Project name?"
required = true
[variables.database]
type = "select"
prompt = "Choose your database"
options = ["mongodb", "postgresql"]
default = "mongodb"
[render]
engine = "minijinja"
exclude = ["node_modules"]
[hooks]
post_generate = []
"#;
    #[test]
    fn parses_documented_manifest() {
        let manifest = Manifest::parse(PRD).unwrap();
        assert_eq!(manifest.template.id, "nestjs-api");
        assert_eq!(manifest.template.name, "NestJS REST API");
        assert_eq!(manifest.template.default_project_name, "my-api");
        assert_eq!(manifest.variables[0].choices, ["mongodb", "postgresql"]);
        assert_eq!(manifest.variables[0].description, "Choose your database");
    }
    #[test]
    fn rejects_unsupported_engine_and_unknown_fields() {
        assert!(Manifest::parse(&PRD.replace("minijinja", "other")).is_err());
        assert!(Manifest::parse(
            &PRD.replace("prompt = \"Choose your database\"", "mystery = true")
        )
        .is_err());
    }
}
