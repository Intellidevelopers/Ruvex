# Troubleshooting

| Symptom | Check | Recovery |
| --- | --- | --- |
| The CLI prints usage on startup | Check whether stdin and stderr are terminals and whether CI, --quiet, --json or --no-interactive is active. | Open a terminal for interactive onboarding, or supply the template and project name to create. |
| An existing destination blocks generation | Inspect the output path. | Choose a new directory, or use --force to retain the previous directory in a sibling backup. |
| Dependency setup fails after generation | Read the generated README and check the toolchain on PATH. | Enter the generated directory and run its setup command. For Python, activate the project virtual environment first. |
| Registry browsing fails | Run ruvex doctor and check the configured registry base URL. | Verify the registry health endpoint and MongoDB connectivity. Use built-ins with --offline while the registry is unavailable. |
| An artifact checksum or signature fails | Check the trusted digest, key, version and source. | Retrieve the intended release from the publisher. Keep the existing installation until verification succeeds. |
| A large Rust build runs out of memory | Inspect the first compiler error and available memory. | Set CARGO_BUILD_JOBS=1 and retry. Windows Tauri projects require the Windows SDK and MSVC toolchain. |

When reporting a problem include the Ruvex version, OS, command, template ID, and sanitized error. Remove passwords, tokens and database connection strings.
