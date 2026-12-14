use super::{project_lock, write_registration, Changes};
use anyhow::{bail, Context, Result};
use std::{fs, path::Path};

#[derive(Clone, Copy)]
enum Framework {
    FastApi,
    Django,
    Flask,
}

impl Framework {
    fn layout(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::FastApi => ("FastAPI", "api/routers", "api/routers/__init__.py"),
            Self::Django => ("Django", "apps", "config/features.py"),
            Self::Flask => ("Flask", "api/blueprints", "api/blueprints/__init__.py"),
        }
    }

    fn files(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::FastApi => &[("routes.py", include_str!("python_feature/fastapi.py"))],
            Self::Flask => &[("routes.py", include_str!("python_feature/flask.py"))],
            Self::Django => &[
                ("apps.py", include_str!("python_feature/django_apps.py")),
                ("urls.py", include_str!("python_feature/django_urls.py")),
                ("views.py", include_str!("python_feature/django_views.py")),
            ],
        }
    }

    fn register(self, source: &str, name: &str, module: &str) -> Result<String> {
        let prefix = format!("/api/v1/{name}");
        let alias = format!("feature_{module}");
        let (import, statement) = match self {
            Self::FastApi => (
                Some(format!("from .{module}.routes import router as {alias}")),
                format!("router.include_router({alias}, prefix=\"{prefix}\")"),
            ),
            Self::Flask => (
                Some(format!("from .{module}.routes import blueprint as {alias}")),
                format!("app.register_blueprint({alias}, url_prefix=\"{prefix}\")"),
            ),
            Self::Django => (None, format!("(\"api/v1/{name}/\", \"apps.{module}\"),")),
        };
        let source = if let Some(import) = import {
            insert(source, "# ruvex:imports", &import)?
        } else {
            source.to_owned()
        };
        insert(&source, "# ruvex:features", &statement)
    }
}

fn insert(source: &str, marker: &str, statement: &str) -> Result<String> {
    let mut lines = source.lines().filter(|line| line.trim() == marker);
    let line = lines
        .next()
        .with_context(|| format!("missing {marker} in Python feature registry"))?;
    if lines.next().is_some() || source.lines().any(|line| line.trim() == statement) {
        bail!("duplicate registration or ambiguous {marker} in Python feature registry");
    }
    let nl = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let indent = &line[..line.len() - line.trim_start().len()];
    // Match a complete line so a marker mentioned in a comment or docstring is left alone.
    let mut updated =
        String::with_capacity(source.len() + statement.len() + indent.len() + nl.len());
    for original in source.split_inclusive('\n') {
        if original.trim_end_matches(['\r', '\n']) == line {
            updated.push_str(indent);
            updated.push_str(statement);
            updated.push_str(nl);
        }
        updated.push_str(original);
    }
    Ok(updated)
}

pub(super) fn detect_and_generate(
    root: &Path,
    name: &str,
    dry_run: bool,
) -> Result<Option<Changes>> {
    let mut found = None;
    for framework in [Framework::FastApi, Framework::Django, Framework::Flask] {
        let registry = root.join(framework.layout().2);
        ruvex_core::paths::reject_symlink(&registry)?;
        if registry.is_file() && found.replace(framework).is_some() {
            bail!("multiple Python feature registries found");
        }
    }
    let Some(framework) = found else {
        return Ok(None);
    };
    let module = name.replace('-', "_");
    if matches!(
        module.as_str(),
        "False"
            | "None"
            | "True"
            | "and"
            | "as"
            | "assert"
            | "async"
            | "await"
            | "break"
            | "class"
            | "continue"
            | "def"
            | "del"
            | "elif"
            | "else"
            | "except"
            | "finally"
            | "for"
            | "from"
            | "global"
            | "if"
            | "import"
            | "in"
            | "is"
            | "lambda"
            | "nonlocal"
            | "not"
            | "or"
            | "pass"
            | "raise"
            | "return"
            | "try"
            | "while"
            | "with"
            | "yield"
    ) {
        bail!("choose a feature name that is not a Python keyword");
    }
    let (framework_name, parent, registry) = framework.layout();
    let path = format!("{parent}/{module}");
    let dest = root.join(&path);
    ruvex_core::paths::reject_symlink(&dest)?;
    let _lock = (!dry_run).then(|| project_lock(root)).transpose()?;
    if dest.try_exists()? {
        bail!("feature package {path} already exists");
    }
    let file = root.join(registry);
    let original = fs::read_to_string(&file)?;
    let updated = framework.register(&original, name, &module)?;
    let files = [
        ("__init__.py", ""),
        ("service.py", include_str!("python_feature/service.py")),
    ];
    let files = files.iter().chain(framework.files());
    let changes = Changes {
        framework: framework_name,
        create: files
            .clone()
            .map(|(file, _)| format!("{path}/{file}"))
            .collect(),
        edit: vec![registry.to_owned()],
        path,
    };
    if dry_run {
        return Ok(Some(changes));
    }
    let staged = tempfile::tempdir_in(root.join(parent))?;
    for (file, contents) in files {
        fs::write(
            staged.path().join(file),
            contents
                .replace("__slug__", name)
                .replace("__module__", &module),
        )?;
    }
    let replacement = write_registration(&file, &updated)?;
    if fs::read_to_string(&file)? != original {
        bail!("feature registry changed; retry generation");
    }
    fs::rename(staged.path(), &dest)?;
    if let Err(error) = replacement.persist(&file) {
        fs::remove_dir_all(dest)?;
        return Err(error.error.into());
    }
    Ok(Some(changes))
}
