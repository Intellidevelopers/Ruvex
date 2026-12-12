# Author a template

Create a directory with a [manifest](manifest-specification.md) named `ruvex.toml` and the files to generate. File contents and paths use MiniJinja expressions, including `{{ project_name }}` and declared variables. `ruvex.toml` itself is not copied. Explicitly mark binary files with `[render] binary` patterns, and exclude dependency directories or secrets with `[render] exclude` patterns. Paths must be relative, portable, and free of symlinks.

Run `ruvex template validate PATH --render` to validate the manifest, render next steps, and exercise generation with the declared defaults in a temporary directory. If a required field has no default, use a normal test generation with explicit values.

The Generated Templates CI job exercises all 20 built-ins with their native toolchains and runs each project's available tests. To reproduce a matrix entry locally, run `pwsh -File scripts/test-generated-template.ps1 -Binary PATH_TO_RUVEX -Template TEMPLATE_ID`. The script writes to a disposable directory and can use `-Offline` when dependencies are already cached. A successful build with no test cases does not establish application behavior.

Validate with `ruvex template validate ./my-template`, register it with `ruvex template add ./my-template`, then generate in an isolated test directory with `ruvex create TEMPLATE_ID project-name`. Test missing values, invalid values, binary files, path rendering, and an existing destination. Test the generated application with its own toolchain; successful rendering alone does not establish that it builds.

Hooks require structured command and argument arrays. They never run by default and each requires a separate interactive approval. Avoid hooks where a README command is sufficient. For registry publication, package a ZIP with `ruvex.toml` at the archive root, calculate the SHA-256 of the exact artifact bytes, and follow [registry](registry.md).
