# Template manifest

Each template has a UTF-8 `ruvex.toml` at its root. Unknown fields are rejected. Version 1 requires `manifest_version = 1` and `[template]` fields `id`, `name`, `description`, `version`, and `language`. IDs and project names start with a lowercase letter and use lowercase ASCII letters, digits and hyphens. Versions use semantic versioning. Optional metadata includes framework, author, license, category, tags, default_project_name, requires_ruvex and documentation.

The table-style example in the PRD is also accepted: `[template] name` supplies the ID when `display_name` is present; `[project] default_name` sets the default project name; `[variables.<name>]` uses `prompt` and `options` as aliases for `description` and `choices`; and `[render] engine = "minijinja"` is accepted. A missing `manifest_version` in this form defaults to 1. `[variables.project_name]` supports `type = "string"`, `required`, `prompt`, and `default`; project names always use the Ruvex slug rule. `[hooks] post_generate` accepts an array of structured hook objects, not shell command strings. Unknown or conflicting fields are rejected. Table-style variable keys are evaluated in TOML map order; conditions must refer to an earlier key.

Optional `next_steps` is a top-level array of MiniJinja strings. `[render]` can specify `exclude` and `binary` glob arrays. The manifest itself is never copied to output. Binary glob matches and non-UTF-8 input are copied without rendering.

Use `[[variables]]` with `name`, `type`, optional `description`, `default`, `required`, `choices`, `pattern`, `min`, `max`, and `when = { variable = "earlier_name", equals = ... }`. Supported types are `string`, `number`, `boolean`, `select`, `multiselect`, `password`, `path`, `email`, `url`, and `confirmation`. Password defaults are prohibited. The render context is a flat map containing `project_name` and active variable names. Rendering is strict: missing values cause an error.

Optional `[[hooks]]` specify `command`, `args`, and `timeout_seconds`. Hooks are not executed when validating, registering, downloading, or generating unless individually approved through `--run-hooks`.

### Conditional output files

Map a template-relative filename to a variable and value under `render.include_when`. Ruvex includes the file only when the resolved value matches. For example, this rule pairs a boolean Docker prompt with its Dockerfile:

```toml
[render.include_when."Dockerfile"]
variable = "docker"
equals = true
```
